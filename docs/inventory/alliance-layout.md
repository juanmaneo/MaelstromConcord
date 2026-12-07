# Alliance layout inventory

Pinned source: Alliance v5.1.1 under `target/alliance-v5.1.1/alliance/src/`.
Deprecation status: none of the declarations listed below is marked deprecated in the selected installed headers.

## RDS (`rds.h`, `rfm.h`, `rtl.h`, `rwi.h`, `rpr.h`, `rut.h`)

### Implemented

| Declaration / behavior | Header reference | Status |
| --- | --- | --- |
| `RDS_LAYER_*` fixed 0..71 layer codes and `RDS_ALL_LAYER` | `rds/src/rds.h:40-129` | Implemented as `RdsLayer`, `code`, `from_code`, and `ALL_LAYER_COUNT`; dynamic technology-to-mask lookup is not included. |
| RDS transformation codes `RDS_NOSYM` through `RDS_SY_RP` and `RDS_SYMMETRY_TABLE` composition | `rds/src/rds.h:66-77`; `rds/src/rut.h:179`; table at `rds/src/rutacces.c:52-64` | Implemented as `RdsTransform`, `code`, `from_code`, and `then` (first this transform, then the argument). |
| `applyrdssym` | `rds/src/rut.h:209`; behavior at `rds/src/rutacces.c:208-264` | Implemented for all eight symmetries with checked coordinate arithmetic. |
| `rdsrec_list` rectangle values | `rds/src/rds.h:512-530` | Partially implemented as an owned `RdsRectangle`; linked-list pointers, opaque `USER`, and layout allocation are intentionally omitted. |
| Layer, equivalence, end-equivalence, deleted, and figure-rectangle flag masks | `rds/src/rds.h:256-270,379-387,472-477`; `rds/src/rut.h:45-54,84-128` | Implemented as constants and independently mutable typed rectangle flag operations. Other MBK/extract flag categories are unported. |
| `RfmRoundHigh` and `RfmRoundLow` | `rds/src/rfm.h:36-50` | Implemented as checked `RdsGrid` rounding operations; the process-global grid is replaced by an explicit validated value. |
| `RDS_PHYSICAL_GRID` | `rds/src/rpr.h:417` | Partially represented by `RdsGrid`; no shared mutable global is provided. |

### Partial or missing declarations

| Declaration group | Header reference | Status |
| --- | --- | --- |
| `rdsins_list`, `rdsfig_list`, `rdsdebug_list`; globals `HEAD_RDSFIG`, `HEAD_RDSDEBUG`, debug switch, names, and dynamic/static layer tables | `rds/src/rds.h:532-635` | Missing; no global mutable database or allocator model is provided. |
| `rdsalloc`, `allocrdsfig`, `allocrdsins`, `allocrdsrec`, `allocrdsdebug`, `rdsfree`, and `free*` | `rds/src/rds.h:638-654` | Missing; ownership replaces C allocation but a database lifecycle is not implemented yet. |
| `addrdsfigrec`, `addrdsinsrec`, `addrdsins`, `addrdsfig`, `addrdsdebug` | `rds/src/rds.h:662-666` | Missing. |
| `delrdsfigrec`, `delrdsinsrec`, `delrdsins`, `delrdsfig`, `delrdsdebug` | `rds/src/rds.h:674-678` | Missing. |
| `viewrdsrec`, `viewrdsins`, `viewrdsfig`, `rdsdebug` | `rds/src/rds.h:686-696` | Missing. |
| MBK conversion functions `segmbkrds`, `viambkrds`, `refmbkrds`, `conmbkrds`, `aboxmbkrds`, `ins*mbkrds`, `figmbkrds`, `modelmbkrds`; RFM view helpers and `roundrdsrec` | `rds/src/rfm.h:68-91` | Missing. |
| `RDS_IN`, `RDS_OUT`, `RDS_TECHNO_NAME`, `RDS_WINDOW_AREA`; `rdsenv`, `getrdsfig`, `loadrdsfig`, `saverdsfig` | `rds/src/rtl.h:35-50` | Missing. |
| CIF/GDS format globals | `rds/src/rtlenv.h:31-38` | Missing. |
| `cifloadrdsfig`, `gdsloadrdsfig`, `cifsaverdsfig`, `gdssaverdsfig` | `rds/src/rtlacces.h:36-39` | Missing. |
| RWI window/list types, `RWI_MAX_REC`, window allocation/free/query/build/destroy/view functions | `rds/src/rwi.h:30-179` | Missing. |
| RPR technology tables, names, physical units, layer mapping, Lynx extraction and S2R settings | `rds/src/rpr.h:37-452` | Missing. Only explicit physical-grid rounding is represented so far. |
| `loadrdsparam`, `viewrdsparam`, `RprTranslateParam` | `rds/src/rpr.h:460-462` | Missing. |
| `RDS_EQUI_MASK`, `RDS_END_EQUI_MASK`, `RDS_DELETED_MASK`, `RDS_YES`, `RDS_NO`, rectangle flag macros | `rds/src/rut.h:45-128` | Implemented equivalence/deletion masks and operations; `RDS_YES`/`RDS_NO` and C macro compatibility are omitted. |
| `rdsrecequi`, `coord_t`, `RDS_SYMMETRY_TABLE` | `rds/src/rut.h:153-179` | Missing; geometry is directly value-based rather than pointer-linked. |
| `searchrdsfig`, `searchrdsins`, `getrdsmodellist`, `applyrdsmode`, flattening, equivalence/unification, polygon conversion and validation (`diag2rec`, `poly2diag`, `ispolyrec`) | `rds/src/rut.h:192-245` | Only `applyrdssym` is implemented; remaining functions are missing. |

## DRUC (`vrd.h`)

| Declaration | Header reference | Status |
| --- | --- | --- |
| `DrucTypeStructPlusRect` number and instance/equivalence/definition links; `MACRO_REGLE_NUM`, `MACRO_LAYER_NUM`, `MACRO_INSTANCE_NUM`, `MACRO_NEXT_EQUI`, `MACRO_NEXT_DEFINE` | `druc/src/vrd.h:27-55` | Partially implemented as `DrucRectangleAnnotation` and typed non-owning IDs. C memory overlays and macro compatibility are omitted. |
| `drucgeterror` rule comment lookup | Declaration: `druc/src/vrd.h:64`; behavior: `druc/src/drucgral.c:63-72`, fallback at `druc/src/drucutil.c:69,151-174` | Implemented as `DrucRuleComments::get` and `get_or_default`; `"No comment"` matches upstream. |
| `drucrdsfig` | Declaration: `druc/src/vrd.h:63`; implementation: `druc/src/drucgral.c:79-...` | Missing; it performs full-window layout flattening, equivalence computation, unification, and minimum-rule checking, depending on mutable DRUC/RDS globals. |
