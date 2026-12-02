# Changelog

All notable changes to this project are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.3.0] - 2026-12-02

### Added

- Multiple insertions (`MINSERT`, object type 8) are read: the fields of an insertion followed by the number of columns and rows and the two spacings (specification 20.4.10). `Insert::grid` (`InsertGrid`) carries the grid as the file states it, `TYPE_MINSERT` names the type code, and the model entity's `array` is filled from it, so a grid of insertions places every cell as the text-format reader's model does. A count that is not at least one is not a grid: the insertion is read as a single placement and the read report says so.
- Fuzz targets (`fuzz/`, cargo-fuzz): `read_database` (whole files), `entity` (one object at a time, with a seed writer for real files) and `stages` (the class, header-variable, object-map and file-header readers). A first campaign (about 8 minutes on `read_database`, 7 on `entity`, 2.5 on `stages`; roughly 14.8 million runs, seeded from 24 whole files and 27,861 single objects of real drawings) found nothing: no panic, no timeout, no out-of-memory.

- A fourth fuzz target, `classed`, gives the entity and object readers a class table, so the kinds a class names (hatch, image, wipeout,
  arc dimension, multileader, table) and the style, layout, image-definition, clip-filter and dictionary readers are reached; `seed
  --classed` writes seeds from real files and reports how many objects each reader reached.
- `read_xrecord` (`Xrecord`, `TYPE_XRECORD`, specification 20.4.79): the data of an XRECORD, split by `Xrecord::groups` into group codes and
  values (`XrecordValue`) and searched by `Xrecord::has_section`. A text group is a length, then a code page byte and the bytes before R2007 and
  UTF-16 from it; a code the reader has no kind for is an error, never a guess.
- A clip says whether it is inverted: the conversion follows the filter's own extension dictionary to its `ACAD_XREC_ROUNDTRIP` record and
  looks for the section `ACAD_INVERTEDCLIP_ROUNDTRIP`, and fills `InsertClip::inverted` (`Some(true)`, `Some(false)`, or `None` when the chain
  names an object the file does not hold or the record cannot be split into groups). Needs `uncad-model` 0.13.0 for the field.

- Block references keep their clip: `read_dictionary` (`Dictionary`, specification 20.4.44) and
  `read_spatial_filter` (`SpatialFilter`, 20.4.94) read the two objects, and the conversion fills
  `InsertEntity::clip` from the reference's extension dictionary (`ACAD_FILTER`, then `SPATIAL`). The twelve
  numbers of each matrix are kept in the order the file writes them -- a row of four, the translation last --
  although the specification calls the order column-major; a clip that cannot be read is reported (`clip that
  could not be read`) and its reference is left unclipped. Needs `uncad-model` 0.13.0 for
  `InsertEntity::clip`.

### Changed

- `SpatialFilter` has a new public field `extension_dictionary` (a struct literal of it needs the field).
- `Insert` has a new public field `grid` (a struct literal of `Insert` needs it).
- `MINSERT` is no longer named among the kinds of entity this reader does not read.

- Built on `uncad-model` 0.13.0.

### Known limits

- The one drawing of the test corpus that holds a clip gives the evidence for its reading (an R2013 file; the
  dictionaries of all 141 files name only objects the files hold). The specification's own example of a spatial
  filter is an R14 object and is not read; no file of R2000 to R2007 holds a clip, so those layouts are read by the
  rules of the specification alone.
- No drawing of the test corpus holds a multiple insertion and there is no independent reading of one to compare with, so the evidence for this reading is the specification and bit streams written field by field from its table (the field order, the attribute count before the grid from R2004, an early end). It has not been checked against a file a CAD application wrote.

## [0.2.0] - 2026-11-06

### Added

- `FileHeader::R2007`, `HeaderR2007`, `read_header_r2007`, `read_directory_r2007`, `read_section_r2007` and the types of the directory (`Directory2007`, `Section2007`, `SectionPage2007`, `PageMapEntry2007`): the container of R2007 (`AC1021`) files. The file header is an error-corrected block; the page map and the section map are Reed-Solomon coded system pages; data pages use a second Reed-Solomon code and R2007's own variant of LZ77. The parity of every codeword is checked, not used to correct, and the 32-bit checksum of every data page is verified, so a damaged page is an error that says which part is wrong. `read_header` now reads an R2007 header, and every reader that takes a version reads R2007: the class definitions and the header variables (strings in a string stream as from R2010, without R2010's second count), the object frames (the R2004 frame plus a string stream) and the entities, including the lock-position bit of an attribute, which R2007 states. `Drawing::open` and `read_database` open R2007 files. Every R2007 file of the test corpus (19) assembles, each section to its stated size, and reads into a model that agrees with the other reader's, entity by entity. The 64-bit checks of the file header and the section map are not read: the parity and the page checksum already decide whether the bytes are intact.
- `HeaderError::Compression`: the compressed file header record of an R2007 file could not be decompressed.
- `read_database_with_facts` and `DrawingFacts`: the entity model together with what the file states about itself -- its version, its code page, the header variables and the name of the current layer -- from one read. `read_database` is this without the facts.
- `Drawing::measurement` and `DrawingFacts::measurement`: `MEASUREMENT`, which a file keeps in its template (the fifth section locator of an R2000 file, `AcDb:Template` from R2004). The description before it counts bytes up to R2004 and two-byte characters from R2007. `DrawingError::Template` for a template that is not what the format documents.
- Tables (`ACAD_TABLE`) of every version are read: the placement they share with a block insertion, the column widths and row heights, every cell (kind, merge, span, text) and the flow direction -- the table's own, else its table style's. `Table`, `TableCell`, `Geometry::Table`, `TableStyle` and `read_table_style` are the new public items; the model's `AcadTableEntity` carries `grid` and `flow` for them. A table is read whole or not at all: its data and its handle stream must end exactly where its fields do, and a table that does not stays an unknown entity. From R2010 a table keeps its content in an embedded content structure; its merged ranges become the spans and covered cells of the grid, and a general value of zero bytes counts as no value. A table style of R2010 and later is read as far as the flow direction needs (the property bit of its own cell style); its title, header and data cell styles are not read.
- `Geometry` gains the `Table` variant.
- `OLEFRAME` and `OLE2FRAME` are named as the kinds of entity this reader does not read (they are kept as unknown entities, as the others are).
- `CodePage::name_of`: the name the DXF files of the same drawings give a code page number (`ANSI_1250`, `ANSI_1251`, `ANSI_1252`), for the numbers the reader knows.

### Changed

- Multileaders and multileader styles are read in R2000 to R2007 files too: the fields the specification marks R2010 (the entity version, the per-line overrides, the attachment directions) are left out, the block labels are read instead (`MultiLeader::block_labels`, `MultiLeaderBlockLabel`), and a style whose layout is told by the extended data of the application that wrote it is read in the one layout that fills its data exactly. All 53 multileaders of the corpus agree with the other reader's model field by field.
- `read_database` lists an insertion's attributes at the top level as well, right after the insertion, as the model's contract says.
- Arc-length dimensions are read in R2000 files too: the class can occur there.
- The arc point of an arc-length dimension without a leader is the first leader point the record stores, as it is for one with a leader (the record keeps the point either way).
- The header-variable reader accepts up to one whole padding byte after the last handle's byte boundary (R2007 files leave one).

### Removed

- `HeaderError::NotYetRead`, `ClassError::NotRead`, `VariablesError::NotRead` and `ObjectError::NotRead`: every version the reader names is read now.

## [0.1.0] - 2026-11-05

### Added

- `PolylinePface`, `PolylineMesh`, `VertexFace` and the mesh vertex types: the polyface mesh and the polygon mesh with the vertices and faces they own. `read_database` converts them to the wireframe the model carries for a mesh -- a polyface mesh's faces edge by edge, a polygon mesh's grid lines row by row, then column by column -- and a mesh whose vertex count is not `m * n` is reported as not read, not guessed.
- `DimensionKind::ArcLength` and the arc-length dimension (`ARC_DIMENSION`, R2004 and later): the dimension line arc point, the extension line origins, the arc centre, the start and end angles, whether only part of the arc is dimensioned, and the leader. `read_database` converts it; the arc point is the first leader point when the dimension has a leader and is left out when it has none.
- `MultiLeader` and `Geometry::MultiLeader`: the multileader entity of R2010 and later -- its leader roots, each with the lines that
  reach it (points, breaks, line type, colour, weight, arrowhead), the text or block it points out, and the settings the entity
  states for itself. The fields follow the public file specification; every multileader of the corpus (47, R2010 to R2018) fills its
  object's data exactly. `read_database` converts it to the model's multileader entity -- its leader roots and lines, its line type
  (the entity's own, or the style's, or each line's, as the format layers them), its arrowhead size, and its text or block -- and
  `read_mleader_style` reads the style an entity names (R2010 and later) for the line type. All 47 multileaders of the corpus agree
  with the other reader's model field by field.
- `CodePage` and `Drawing::code_page`: a drawing before R2007 stores its text as bytes in the code page the file header declares
  by number, and `read_database` now turns text past ASCII into characters through that page. The public file specification
  gives no table of numbers, so only numbers observed against a second statement of the same drawing are known -- 28, 29 and
  30, which DXF files of the same drawings name `ANSI_1250`, `ANSI_1251` and `ANSI_1252` -- and any other number is not
  decoded: its text stays as bytes and the conversion reports it, as before, rather than guess a page. Dependency added:
  `encoding_rs` (licence `(Apache-2.0 OR MIT) AND BSD-3-Clause`; `BSD-3-Clause` joins the allowed licences).
- `detect_version`: the version a DWG file declares in its first six bytes. R2000 to R2018 (`AC1015` to `AC1032`) are read; R13 and R14 are named and refused; anything else is an error that shows the bytes it found.
- A corpus test that checks, file by file, that the answer agrees with the six bytes.
- `read_header`: the file header. For R2000 the section-locator list, with its 16-bit checksum and closing sentinel checked; for R2004, R2010, R2013 and R2018 the masked header block is unmasked, its identifier and 32-bit checksum checked, and the positions of the page map and section map returned. R2007 is an explicit "not read yet" error. A checksum, identifier or sentinel that does not match is an error that says what was found.
- A corpus test over real files: every R2000 to R2018 header passes its checksum and its stored offsets lie inside the file.
- `read_directory`, `read_data_page`, `read_section`: for R2004, R2010, R2013 and R2018, the section page map and the section map (compressed system pages, checksummed), data pages (masked 32-byte header, header and payload checksums), and a section assembled from its pages into exactly its stated size. The decompressor refuses a copy from before the start of the output, an opcode the format does not use, and any output length other than the stated one. A section marked encrypted is refused rather than returned.
- `BitReader`: the bit-packed value forms the format uses -- bit, bit triplet, bitshort, bitlong, bitlonglong, bitdouble (with and without a default), raw values at any bit alignment, modular chars and shorts, handle references, object types. Reading past the end of the data and the codes the format marks as unused are errors, never a zero.
- `read_classes`: the class definitions of an R2000, R2004, R2010, R2013 or R2018 file (R2000 does not state how many objects a class holds), with the section's checksum checked and, from R2010, the main stream and the string stream required to meet where they should.
- A corpus test that reads the class definitions of every R2004-family file.
- `read_object_map`, `read_object_frame`: the object map (checksummed blocks of handle and position increments) and the frame of each object -- its size, its type code and its checksum. An entry whose position lies outside the object data is left for the caller to see; an object whose checksum or size does not hold is an error, not a guess.
- A corpus test over the object maps and object frames of real files.
- `read_entity`: the common data every entity has (handle, extended data, graphic flag, colour, linetype scale, line weight, visibility) and the geometry of lines, circles, arcs and points. Any other kind of object is left alone. The object map and the frames now also check that the object found at a position states the handle the map gave it.
- A corpus test that reads every line, circle, arc, point, lightweight polyline, ellipse, solid, 3D face and block insertion of real files.
- `read_entity` reads solids (thickness, elevation, four corners, extrusion) and 3D faces (the first corner whole, the others difference-coded against the one before, and which edges are invisible).
- `read_entity` reads ellipses and elliptical arcs: the centre and the semi-major axis vector (both in world coordinates), the extrusion, the axis ratio and the start and end angles (eccentric anomalies in radians).
- `read_entity` reads block insertions: the insertion point, the scale (stored as all ones, one value with the others defaulting to it, or three values), the rotation, the extrusion and whether attributes follow. The inserted block is named by a handle in the handle stream, which is not read yet.
- `read_entity` reads lightweight polylines: the vertices (the first stored whole, the rest difference-coded against the previous one), the bulge and width of each segment, the constant width, the closed flag, elevation, thickness and normal. A count the stream states is bounded by the bits left, so damaged data cannot allocate.
- `read_entity` also reads the handle stream of an entity: its `references` (owner, persistent reactors, extension dictionary, layer, and the linetype, material and plot style when the entity has its own) with every relative handle resolved to an absolute one, and for a block insertion the block header it inserts, its attributes and its sequence end. `BitReader`'s `HandleRef::resolve` does the resolving.
- `read_entity` now checks that an entity's fields fill its main data stream exactly and that its handles reach the end of the object's data; an entity that is read wrongly stops being read quietly. For R2007 and later the string stream that precedes the handles is located (its size field may continue in a second short).
- `read_entity` reads text: the insertion and alignment points, elevation, extrusion, thickness, oblique angle, rotation, height, width factor, justification, generation flags, the style reference and the value (`TextValue`: bytes in the drawing's code page before R2007, UTF-16 from R2007, where it is read from the string stream). `BitReader::text` reads the two forms.
- `read_block_name`: the name of a block header, so that the block a block insertion inserts can be named.
- `read_entity` reads attributes and attribute definitions: a text with a tag, flags (invisible, constant, verify, preset), whether the position is locked (R2010 and later) and, for a definition, the prompt. The layout from R2010 on -- a byte after the text, the attribute type before the tag from R2018, one more byte after the lock flag in a definition -- is what real files show; a multiline attribute (an embedded multiline text) is refused as unsupported.
- `read_entity` reads multiline texts (MTEXT): insertion point, extrusion, x axis, rectangle and extents sizes, character height, attachment, drawing direction, line spacing and the text with its formatting codes as stored; from R2018 the redundant fields and the column data of a text that is not annotative are read too.
- `read_entity` reads dimensions of all seven kinds (ordinate, linear, aligned, three-point and two-line angular, radius, diameter): the data every dimension has -- the text middle, the typed text, the rotations, the insertion scale of the block that draws it, the line spacing, the measurement -- and the points of the kind, named by their DXF group numbers; the handles of the dimension style and of the anonymous block. `read_dimstyle_name` reads the name of a dimension style.
- `read_entity` reads splines: the degree, the knots, the control points with their weights and the closed and periodic flags, or the fit points with the tolerance and the end tangents. Up to R2010 the stated scenario tells which of the two the file gives; from R2013 the fit-point flag does, because real files state a fit-point spline with scenario 1.
- `read_entity` reads 2D and 3D polylines and their vertices: a polyline's flags, curve type, default widths, thickness, elevation and extrusion and the handles of the vertices it owns (R2000 names the first and the last, later versions all of them) and of its sequence end; a 2D vertex's flags, point, widths (a negative start width states both), bulge, identifier and tangent; a 3D vertex's flags and point.
- `read_entity` reads rays, infinite lines, traces and geometric tolerances: a ray's or infinite line's point and direction, a trace's corners (the same form as a solid), a tolerance's insertion point, direction, extrusion and text, with the handle of its dimension style.
- `read_entity_with_classes` reads hatches -- the boundary paths (polylines, and edges: lines, circular and elliptical arcs, splines), the solid or pattern fill with its pattern lines and dashes, the style, the seed points, the gradient flag from R2004 and the handles of the boundary objects. A hatch has the fixed type code 78 in R2000 and is an object of a class in later versions, so the class table of the file is passed in. `read_entity` is the same without classes.
- `HeaderR2000::section`: the bytes of a section the R2000 locator list names. The class definitions, the object map and the object frames of R2000 files are read with the same readers as later versions, from those bytes and from the file itself.
- A corpus test that reads the table of contents of every R2004-family file, checks every listed page, assembles every section, and checks that the header and class sections open with their documented sentinels.
- `read_layer`: a layer table entry -- its name, flags (frozen, off, frozen in new viewports, locked, plot, and the line weight code in bits 5 to 9), colour (a colour number or a true colour; R2004 and later state it as a long whose top byte names the way) and the handles of its owner, external reference block, plot style, material and linetype. The main stream must end exactly where the colour does. Before R2007 the name is followed by a bit, a short and a bit; from R2007 by one short.
- `read_linetype_name`: the name of a linetype, so that the linetype an entity or a layer points to can be named.
- `CommonEntity::rgb` and `CommonEntity::transparency`: the true colour and the transparency an entity states, which were skipped until now.
- The corpus test checks that every layer an entity names has an entry and that a layer's owner and linetype are objects of the right kind.
- `read_block_header`: a block header -- its name, the anonymous, attribute-definition, external-reference and overlay flags, the base point, the external reference path and the description. The main stream must end exactly where the fields do; an external reference states no count of owned objects. The handles after the owner are not read yet.
- `read_entity` reads viewports (type 34): the window (centre, width, height), the view (target, direction, twist, height, centre, lens length, clip distances), snap and grid, the status flags, the plot style sheet name, the viewport's UCS, the shade plot mode (R2004 and later) and, from R2007, the grid major count and the default lighting fields; the handle stream gives the frozen layers, the clip boundary and the named and base UCS. The handle stream has a base UCS handle from R2000 on and a shade plot handle on every version from R2007.
- `read_entity_with_classes` reads raster images: the insertion point, the pixel vectors, the size, the display flags, brightness, contrast, fade and the clip boundary in pixel coordinates (two corners for a rectangle), with the image definition named by handle.
- `read_image_definition`: an image definition (class `IMAGEDEF`): the file path, the size in pixels, the size of a pixel, whether it is loaded and the resolution unit.
- The size of a stored graphic in the common data of an entity is read as a bitlonglong with a plain three-bit length (R2010 and later). The specification points to the bit triplet for the length; files with a graphic of 164 bytes show `001` and one byte. Entities that carry a graphic (raster images with a clip boundary) were unreadable from R2010 before.
- `read_entity` reads leaders (R2000 and R2004): the annotation type, the path type, the vertices, the leader plane (origin, extrusion, x direction), the offset to a block insertion point, the end point projection, the size of the text box, the hook line and arrowhead flags, and the annotation and dimension style by handle. A leader of R2010 or later is refused with an error that says so: in the files seen the part after the vertices is shorter than the fields the specification lists.
- `read_entity` reads multilines: the scale, the justification, the base point, the extrusion, whether the path is open or closed, and each vertex with the direction of its segment, its miter direction and, for every line of the style, the segment and area fill parameters; the style is named by handle. `read_mlinestyle_name` names a multiline style.
- `read_dim_style`: a dimension style -- the settings dimension values and their texts depend on (prefix and suffix, scale, arrow size, rounding, tolerances and limits with their values and decimal places, zero suppression, text height and gap, length factor, linear and angular unit formats, fraction format, arc symbol) and the text style by handle. The other dimension variables are read in the order of the specification and dropped; the main stream must end exactly where they do.
- `read_header_variables`: the drawing-wide settings of an R2000, R2004, R2010, R2013 or R2018 file -- units, extents and limits of model and paper space, the user coordinate systems, point and angle conventions, line type scale, timestamps, the current layer, text, line type, dimension and multiline styles, the dimension defaults, the handles of the table control objects, the named dictionaries, the model and paper space blocks and the three built-in line types, and the GUIDs. The section's checksum is checked, and the main, string and handle streams must each end where the format puts their end. Three places where real files differ from the specification are taken from the files: the menu name is present in every version, the group from `XCLIPFRAME` to `PROJECTNAME` is present from R2004, and from R2010 the four trailing shorts follow the handle stream instead of the main stream.
- A corpus test that reads the header variables of every R2000 to R2018 file, and checks that the handles they name are objects of the kind the format says (blocks, layers, line types, styles, control objects).
- `read_database` and `Drawing`: a whole drawing read into the `uncad-model` entity model. `Drawing::open` checks the version, the file header, the class definitions, the header variables and the object map and keeps the bytes objects are read from; `read_database` converts the header variables the model keeps, the layer table, the block records (name, base point, external reference) and, for now, lines, circles, arcs and points, each with its common data. The entities of a block are in drawing order -- the list the block header keeps from R2004, the chain from its first entity to its last in R2000 -- and what model space and the paper spaces own is also listed at the top level. Nothing is dropped silently: the drawing's diagnostics name, with a count, each kind of entity that is not converted yet and each object that could not be read. A text in a code page other than ASCII is not turned into characters (the page would have to be guessed); the object it names is left out and reported.
- `read_entity_links`, `EntityLinks`: the neighbours of an entity in its block, read for an entity of any kind. `References` now carries them. `BlockHeader` now carries the entities the block owns, and `TableColor` the colour number next to a packed colour.
- An example, `to_json`, that writes a drawing as the model's JSON, and a corpus test of whole drawings: the same bytes give the same drawing, every entity names a layer the drawing has, the top level is what the spaces own.
- `read_database` now converts every table the model carries -- dimension styles, multiline styles (the offsets of their lines), layouts with their plot settings, image definitions -- and these kinds of entity: lightweight and 2D and 3D polylines, solids, traces, rays, infinite lines, ellipses, 3D faces, texts, attribute definitions, block insertions with their attributes, multiline texts, splines, dimensions (with the style variables each one overrides for itself), leaders, hatches (pattern and gradient fills), raster images, wipeouts, multilines, viewports and geometric tolerances. The finished drawing equals the one another reader builds from the same file, field by field, for every one of these in the 111-file public corpus.
- Block names: an anonymous block is numbered by its place in the block table, which the table's control object lists (`read_block_control`); blocks that share a stored name (the paper space of each layout) are told apart by that place, the current paper space keeping the bare name.
- Extended data is kept on every entity (`CommonEntity::extended_data`, `ExtendedData`).
- `read_style_name`, `read_appid_name`, `read_mline_style`, `read_layout`: the names of the text styles and registered applications, the multiline styles and the layouts.
- The leaders of R2010 and later are read: those files leave out the size of the text box, which earlier files state after the end-point projection (`Leader::box_height` and `box_width` are `Option`). Wipeouts are read the way a raster image is. The gradient of a hatch is kept (`Hatch::gradient`). `Image::clip_inside` is now `clip_mode`, the bit as stored.
- An entity of a kind this reader does not read is returned as `Geometry::Unread(name)` with its common data and references instead of being left out.

### Changed

- Depends on `uncad-model` 0.12.0: entity IDs are decimal strings in the model this crate builds.
