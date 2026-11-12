# Third-party material

## Reference documents (read, not copied)

| Document | Used for | Terms |
|---|---|---|
| *Open Design Specification for .dwg files*, Open Design Alliance | The structure of the format: version bytes, headers, sections, objects | Published for download by its author; used as a reference. No text or code is copied into this repository. |

## Code and algorithm descriptions

A point where the specification is silent and an implementation under a permissive license had to be consulted is recorded here, with the implementation, its license, what was learned and where it is used.

| Implementation | License | What was learned | Used in |
|---|---|---|---|
| ezdxf (documentation and the description of its clipping module) | MIT | The inverted state of a block reference's clip is stored as a section named `ACAD_INVERTEDCLIP_ROUNDTRIP` (a group 102) in the record `ACAD_XREC_ROUNDTRIP` of the clip filter's extension dictionary. The specification does not describe it. No source text is copied. | `read_xrecord` consumers in the conversion (`inverted_clip`) |
