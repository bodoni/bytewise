# Plan: serialization via an object graph

## Goal

Writing tables with offsets, such as `GDEF`, `GPOS`, `GSUB`, and `COLR` in
`opentype`, used to rely on hand-written code per structure that computed
offsets and laid out children. Identical subtables were shared only among the
children of one parent (`offset::arrange` in `opentype`, marked as a temporary
solution), whereas compilers share coverages, class definitions, mark arrays,
anchors, and the like across subtables and lookups. Consequently:

- written tables were larger than the original ones, between 12 percent smaller
  and 24 percent larger for `GPOS` and `GSUB` of the fonts measured;
- some tables did not fit into 16-bit offsets at all, such as `GPOS` of Noto
  Serif Bengali, which is 62,682 bytes in the original and exceeded 64 KiB when
  written;
- every new table required a writer of its own, with offsets, counts, and
  layout handled by hand.

The goal is twofold:

1. Serialize tables as graphs of objects, with identical objects shared across
   the whole table and the placement of objects decided for the table as a
   whole, so that written tables are about as compact as the original ones and
   fit into their offsets whenever the original ones do.
2. Derive the writing of most structures from their declarations via `table!`,
   the same way reading is derived, so that table-specific code is limited to
   what cannot be declared.

## Status

Both parts are in place in `bytewise`, and `opentype` is converted except for
contextual lookups and the clip list of `COLR`. `GPOS` of Noto Serif Bengali
is now written at its original size, and written tables are at most the size
of the original ones except for `GSUB` of fonts with contextual lookups (see
Results). `bytewise` 0.8, `postscript` 0.24, and `truetype` 0.53 are published;
`opentype` 0.45 builds and passes its tests against them.

## Background

Both reference implementations work this way:

- HarfBuzz serializes via a context with a stack of objects (`push`, `pop`, and
  `add_link`), where popping an object shares it with an identical one if
  present, and resolves overflows in a separate repacker by ordering objects,
  duplicating shared ones, and promoting lookups to extensions.
- googlefonts/fontations (`write-fonts`), as far as known, generates both
  reading and writing from one set of definitions, with typed offsets that hold
  the referenced object, and packs the resulting graph in a similar way.

## Design

### Typed offsets

Implemented in `bytewise::offset`. Offsets are types that hold the referenced
object and dereference to it:

```rust
pub struct Offset16<T>(pub T);
pub struct Offset24<T>(pub T);
pub struct Offset32<T>(pub T);
```

A nullable offset is `Option<Offset16<T>>` and so on. A structure has one field
per field of the specification, typed accordingly:

```rust
table! {
    /// A mark-to-mark attachment.
    pub struct MarkToMark { // MarkMarkPosFormat1
        format: u16 = 1,                            // posFormat
        mark1_coverage: Offset16<coverage::Record>, // mark1CoverageOffset
        mark2_coverage: Offset16<coverage::Record>, // mark2CoverageOffset
        mark_class_count: u16,                      // markClassCount
        mark1s: Offset16<mark::Records1>,           // mark1ArrayOffset
        #[given(|this| this.mark_class_count)]
        mark2s: Offset16<mark::Records2>,           // mark2ArrayOffset
    }
}
```

Reading an offset via `graph::Read`, given the base of the object holding it,
reads the integer, jumps relative to the base, reads the object with its own
position as the base, and jumps back; a null offset is an error unless the
offset is optional, in which case it is `None`. Writing an offset writes the
object into a graph as a separate object and links it; `None` is written as
zero.

Offsets relative to something other than the start of the structure holding
them are modeled by choosing objects accordingly: for instance, the device
tables of the value records of a pair set are relative to the pair set, which
is the object, and the value records are written inline into it.

### Graph

Implemented in `bytewise::graph`. A graph keeps a stack of objects under
construction and a list of closed objects:

```rust
impl Graph {
    pub fn open(&mut self);
    pub fn give<T: value::Write + ?Sized>(&mut self, value: &T) -> Result<()>;
    pub fn put<T: graph::Write + ?Sized>(&mut self, value: &T) -> Result<()>;
    pub fn put_given<T, U>(&mut self, value: &T, parameter: U) -> Result<()>;
    pub fn link(&mut self, size: Size, target: Index) -> Result<()>;
    pub fn close(&mut self) -> Result<Index>;
    pub fn build(self, root: Index) -> Result<Vec<u8>>;
}
```

- `open` starts an object, which becomes the current one; objects nest.
- `give` appends the bytes of a value to the current object.
- `put` and `put_given` write a value together with the objects it refers to,
  so that inline structures are written into their enclosing object and their
  offsets land in it.
- `link` reserves an offset of the given size at the current position of the
  current object and records a link to an object closed earlier, which need not
  be a child of the current one.
- `close` compares the closed object with the ones closed before, by its bytes
  and its links, and returns the index of an identical one if present. Since
  children are closed before their parents, identical subgraphs are shared
  anywhere in the table.
- `build` orders the objects reachable from the root, resolves overflows, and
  writes the bytes with the offsets filled in.

The traits connecting graphs to types take a parameter, which conveys the
context a value depends on, such as flags held by the object holding it:

```rust
pub trait Read<T = ()>: Sized {
    fn read<U: tape::Read>(tape: &mut U, base: u64, parameter: T)
        -> Result<Self>;
}

pub trait Write<T = ()> {
    fn write(&self, graph: &mut Graph, parameter: T) -> Result<()>;
}
```

They are implemented for numbers and other plain values via `graph!`, for
slices, vectors, and boxes element-wise, and for the offset types.

### Ordering

Every offset is unsigned and relative to the start of the object holding it, so
the objects have to be ordered so that each parent precedes its children. Among
such orders, children should be close to their parents to keep 16-bit offsets
within reach. The objects are placed via Kahn's algorithm with a priority
queue: among the objects whose parents are all placed, the one with the
smallest distance from the root goes next, with ties broken by the order of
closing. Distances are computed via Dijkstra's algorithm, where following a
link adds the size of its target and a penalty for its width: 0 for 16 bits,
2^16 for 24 bits, and 2^24 for 32 bits, which is the reach of the narrower
offsets. Unlike in HarfBuzz, which adds 2^16 also for 16-bit links and thereby
ranks objects by depth before size, closeness among 16-bit links is measured in
bytes alone, while objects behind wider offsets still go after those behind
narrower ones, which places the subtables of extensions at the end by itself.

### Overflow resolution

Overflows are resolved by a single rule applied one offset at a time: the
target of the first offset in the order of placement that does not fit is
attached to the object holding it, which means that it is placed right after
that object, together with the other objects attached to it. A target that is
attached elsewhere or referred to by other objects is copied first, and the
copy takes its place in all the links of the object. Ordering then works on
blocks, each being an object not attached to any other followed by the objects
attached to it, recursively. The loop ends with the bytes, or with an error
when the offending target is attached to the object holding the offset
already, in which case no reordering can bring it closer. It is guaranteed to
end, since each link causes at most one attachment, and copying at most
unfolds the graph into a finite tree.

The remedies beyond reordering, which change the structure of tables, are:

1. Promoting lookups of `GSUB` and `GPOS` to extensions, which moves their
   subtables to the end behind 32-bit offsets. This is specific to those tables
   and is to be provided by them via a hook rather than by graphs.
2. Splitting subtables that are too large on their own.

They are added only if real fonts require them, which none has so far.

### Macros

Implemented in `bytewise`. Reading mirrors writing via `graph::Read`, which
reads a value as part of an object given its base, the position offsets are
relative to: values held inline share the base of the object holding them,
whereas values behind offsets are objects of their own, as in OpenType, where
records such as `ScriptRecord` hold offsets relative to the enclosing table.

`table!` follows the syntax of structures and derives everything from the
declaration:

1. A plain `table!` defines, reads, and writes a structure; `@read` limits it
   to defining and reading, and `@define` to defining.
2. Every field is read via `graph::Read` with the base passed on and written via
   `graph::Write`, so fields of offset types need no closures, and
   `value::Read` and `value::Write` go through a graph with the current position
   as the base.
3. `#[count(field)]` ties an array to the field counting it. Reading uses the
   count to size the array, and writing writes the length of the array in place
   of the count, so that modifying arrays, as pruning does, keeps counts
   consistent.
4. `name: Type = value` declares a constant, such as a format or a version,
   validated when read.
5. `#[given(|this| parameter)]` reads and writes a field given a parameter
   computed from the table read so far or being written, and `#[if(|this|
   condition)]` reads and writes a field only if the condition holds, leaving it
   at its default otherwise. A table annotated with `#[given(name: Type)]`,
   before its other attributes, is itself read and written given a parameter,
   which its fields refer to by the name, and also implements `walue::Read` and
   `walue::Write` with it.
6. Types read and written on their own get the graph traits via `graph! { Type
   }`, which `flags!` and `choices!` use; `flags!` and `choices!` follow the
   syntax of structures and enumerations, respectively.

A graph has two verbs in line with tapes: `give` writes the bytes of a
`value::Write` value, and `put` writes a `graph::Write` value together with the
objects it refers to. Closures remain available for fields whose reading
cannot be declared, receiving the table read so far, the tape, and optionally
the base, and such fields are written as they are, so tables whose closures do
not mirror writing are to be marked `@read`.

Structures whose layout cannot be declared keep hand-written implementations of
the graph traits that use the same calls: arrays whose length is given by a
parameter (mark-to-mark, base, and ligature records, and pair-adjustment class
records), feature records, whose parameters depend on the tag, the lookup list
and the directories of `GSUB` and `GPOS`, which are generic over the subtable
type, and `COLR`, whose header holds a count after the offset to the array it
counts and whose paints form a graph keyed by their offsets in the original
table, each written once as an object of its own.

### Values given a parameter

`walue::Read<T>` and `walue::Write<T>` take the parameter as a type argument
rather than an associated type, the same way as the graph traits, so a type can
be read given several kinds of parameters, and borrowed parameters need no
lifetime on the trait:

```rust
impl walue::Read<&GlyphMapping> for Table { .. }
```

`value::Read` and `value::Write` remain without a parameter, so that the common
case needs no `()`.

## Steps

1. `bytewise`: graphs with sharing, ordering, and overflow resolution, the
   offset types, and the graph traits, with unit tests (done).
2. `bytewise`: the extensions of `table!` (offset fields, tied counts,
   parameters, and conditions) and the syntax of structures, with unit tests
   (done).
3. `opentype`: conversion of `GDEF`, `GPOS`, `GSUB`, and `COLR`, keeping the
   round-trip tests passing at every step (done except for contextual lookups
   and the clip list of `COLR`).
4. `bytewise`: counts that differ from the length of the array they count, such
   as the glyph counts of contextual rules and ligature components, which
   include the first glyph, and counts given by a parameter.
5. `opentype`: conversion of contextual lookups and the clip list of `COLR`,
   and removal of the `offset` module with `offset::arrange`.
6. `truetype`: conversion of `cmap`, whose writer shares identical encodings by
   hand, and of other structures with offsets as they are written.
7. Downstream (`webtype`, `font`, and `inctype`): the switch from `typeface` to
   `bytewise`, updates for the changed fields, and conversion of the patch
   formats of `inctype`.

## Results

Sizes in bytes of tables written after reading, against the original ones:

| Font                 | `GPOS`        | `GSUB`        | `COLR`              |
| -------------------- | ------------- | ------------- | ------------------- |
| Adobe VF Prototype   | 45236 / 45236 |               |                     |
| Crimson Text         | 10388 / 10388 | 2014 / 1858   |                     |
| Gingham              | 2438 / 2438   |               |                     |
| Kalnia Glaze         | 15622 / 15622 | 1070 / 1018   | 30172 / 30172       |
| Kaushan Script       | 24060 / 24236 |               |                     |
| Londrina Solid       | 11412 / 11920 |               |                     |
| Noto Color Emoji     |               | 28910 / 28894 | 1078260 / 1078260   |
| Noto Serif Bengali   | 62682 / 62682 | 11628 / 11356 |                     |
| Open Sans            | 42 / 56       |               |                     |
| Source Serif Pro     | 24308 / 24440 |               |                     |

`GDEF` is written at its original size for all fonts. The `GSUB` tables of the
other fixtures are at most their original sizes. The ones above them all
contain contextual lookups, which are still written by hand.

## Compatibility

Merging offset fields with the fields of the objects they refer to changes the
public structures of `truetype` and `opentype`: `coverage_offset` and `coverage`
become a single `coverage` of type `Offset16<coverage::Record>`, accessed via
dereferencing. Together with the syntax of `table!` and the type parameter of
`walue`, this requires minor versions of all crates involved, which are below
1.0, and updates downstream, where calls of `take_given` with explicit types
need one more `_`.

## Risks and open questions

- Comparing objects when closing them requires hashing their bytes and links.
  Writing `COLR` of Noto Color Emoji, with over 80,000 paints, takes about 50
  milliseconds against 22 before.
- Overflow resolution repeats the ordering after each attachment and finds
  sharing by scanning all links, which might be slow for large tables; if so,
  every overflowing offset can be attached in one round.
- Paints of `COLR` referring to themselves, directly or not, are rejected when
  written, since graphs cannot express cycles; the specification forbids them,
  and reading still tolerates them.
- Whether `build` should return a result with the positions of objects, which
  table-keyed patches in `inctype` might use, is to be decided when needed.
- Whether tied counts should be validated when read, rejecting arrays whose
  counts disagree with other information, is to be decided per case.

## Testing

- Unit tests of graphs and the macros in `bytewise`.
- Round-trip tests in `opentype` and `truetype` (read, write, read, and compare
  ignoring offsets, and write again to check stability), which exist for
  `GDEF`, `GPOS`, `GSUB`, and `COLR` and are kept passing throughout.
- Sizes of written tables compared with the original ones on the fixtures and
  on larger fonts, recorded above.
