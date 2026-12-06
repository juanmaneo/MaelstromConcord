# Generic schematic editor: design notes

Status: draft. Nothing in this document is implemented yet. The editor is planned after the
Concord/Maelstrom port is complete. This note records the design so it can be reviewed before
any code is written.

Several ideas in this note come from the author's master's thesis (mémoire) at UPMC/LIP6: the
use of SVG as the element in both the schematic editor and the toolbar, variants shown or hidden
within a single SVG file, and parameter panels driving SPICE or HSpice through TCL/expect.

## Goal

A schematic editor that is independent of the netlist format and the simulator. It should:

- edit schematics for any netlist type, not just one SPICE dialect;
- use SVG as the single source for both toolbar icons and schematic symbols;
- let one SVG file describe several device variants by showing or hiding named groups;
- drive simulators (SPICE, HSpice, and others) through a backend adapter, with the parameter
  panel controlling device values.

## Non-goals (first iteration)

- Layout or place-and-route. That belongs to Maelstrom's layout tools.
- Multi-simulator feature parity. The first backend is one simulator; others are adapters added
  later.
- Hierarchical schematics. The data model should not block them, but the first version is flat.
- Choosing a GUI toolkit. The core must not depend on one.

## Terminology

| Term | Meaning |
| --- | --- |
| Symbol | Reusable graphical definition: one SVG file, its pins, and its parameter schema. |
| Variant | A named set of visible SVG groups within a symbol, such as `nmos` or `pmos`. |
| Instance | A placed symbol and variant in a schematic, with parameter values. |
| Net | A named electrical connection between instance pins. |
| Netlist format | Textual rules for writing a schematic (for example SPICE or HSpice). |
| Backend | Adapter that runs a simulator and returns results. |

## Symbols as SVG

A symbol is one SVG file with the following conventions:

- Each variant is a `<g>` element with a stable `id`, for example `id="variant-nmos-body"`.
- Each pin is an element with a stable `id` and a `data-pin` role, for example
  `<circle id="pin-d" data-pin="d" .../>`.
- Pin IDs are the names used by netlists and nets. They are part of the symbol's public
  interface and must not change once a library uses them.

The same SVG is used in two places:

1. The toolbar, rendered at icon size, showing the default variant.
2. The schematic canvas, rendered at schematic scale, showing the variant placed on it.

Because both come from the same file, the toolbar icon cannot drift from the symbol.

### Variant definitions

Variants are declared separately from the SVG, so the SVG stays a plain drawing:

```toml
[symbol]
file = "mos.svg"

[[variant]]
name = "nmos"
show = ["variant-nmos-body", "variant-gate", "variant-bulk-nmos"]

[[variant]]
name = "pmos"
show = ["variant-pmos-body", "variant-gate", "variant-bulk-pmos"]
```

Groups not listed in a variant are hidden. This allows a single drawing to serve several device
types without duplicating geometry.

### Parameter schema

Each symbol declares the parameters its panel edits. The schema is independent of any simulator:

```toml
[[param]]
name = "w"
type = "length"
default = "1u"
unit = "m"

[[param]]
name = "l"
type = "length"
default = "0.18u"
unit = "m"
```

The mapping from schema names to netlist keys (for example `w` to `W=`) belongs to the netlist
format, not to the symbol.

## Core data model

The editor core holds the following, with no simulator or netlist syntax:

- `Library`: symbols and their variants, loaded from files.
- `Schematic`: instances, nets, and the pin-to-net connections.
- `Instance`: symbol reference, variant name, parameter values, placement.
- `Net`: name plus a set of `(instance, pin)` endpoints.

Connectivity is stored as nets, not as drawn wires. Wires are a display concern and can be
derived from nets. This keeps netlist generation independent of how the schematic looks.

### Relation to the Rust port

The port already has a Hurricane-style database (`maelstrom::DataBase`) with cells, instances,
nets, and terminal-netlist flags. The editor should reuse that model where it fits, rather than
introduce a parallel one. The mapping (cell to schematic, instance to instance, net to net) must
be checked against the port's API before the editor's data model is fixed.

## Netlist formats

A netlist format is a pure function from `Schematic` to text. It is responsible for:

- writing instance lines, including parameters from the instance's values;
- writing net names and subcircuit or model headers;
- declaring which parameter schema names map to which netlist keys.

A format does not run anything. Formats should be testable with golden files: a fixed schematic
produces a fixed netlist.

## Simulator backends

A backend runs a netlist and returns results. It is separate from the format so that one format
can be used with more than one simulator.

Expect/TCL driving is the riskiest part of the old design to port. The proposed replacement is a
child process with an explicit request/response protocol:

- one command per line, with an explicit terminator line for each response;
- a timeout on every request, with the child killed on expiry;
- error output captured and returned with the failing request;
- no pattern matching on prompts.

Expect-style matching depends on prompt text, which varies across simulators and versions. The
explicit protocol trades some convenience for predictable failure modes. The protocol must be
verified against the target simulator before it is relied on.

## Prior art: CAIRO+ analog schematic editor (2009)

Source: pre-defense slides for the ACSI project, "Éditeur de schémas analogiques" (Master 1,
12 March 2009, draft). The slides are in French. This section summarises their text. The overview
and device-window figures are not reproduced here.

The earlier tool was a C++/Qt schematic editor on top of Hurricane data structures. Its purpose
was to give CAIRO+ users a graphical way to enter analog schematics and export a CAIRO+ input
file.

### Objectives

- Provide a graphical tool for entering analog schematics for CAIRO+.
- Make device placement easy.
- Make connectivity easy to enter.
- Allow each device to be configured.
- Generate a CAIRO+ file.

### Features listed in the slides

- Instantiate devices by drag and drop. A dialog sets the device name and whether the bulk version
  is used.
- Zoom and multi-select on the schematic.
- An export button that writes CAIRO+ input.
- A parameter window and an operator-selection window, both always accessible. Entries are not
  validated.
- Add, delete and move devices and signals with the mouse.
- Signals have no direction. They are renamed through a dialog.
- No routing and no automatic placement.

### Device window

Three device types, each in an N version and a P version: transistor, current mirror, and
differential pair.

### Parameter window

The slides list the CAIRO+ operators the tool handles. Each operator has a fixed set of parameters:

| Operator | Parameters |
| --- | --- |
| `OPW(VEG)` | Temp, IDS, L, VEG, VD, VS |
| `OPW(VGS,VG)` | Temp, IDS, L, VGS, VD, VG |
| `OPW(VGS,VS)` | Temp, IDS, L, VGS, VD, VS |
| `OPW(VG,VS)` | Temp, IDS, L, VG, VD, VS |
| `OPW(VEG,VB)` | Temp, IDS, L, VEG, VD, VS, VB |
| `OPW(VGS,VG,VB)` | Temp, IDS, L, VGS, VD, VG, VB |
| `OPW(VGS,VS,VB)` | Temp, IDS, L, VGS, VD, VS, VB |
| `OPW(VG,VS,VB)` | Temp, IDS, L, VG, VD, VS, VB |

### Acceptance procedure with CAIRO+

1. Enter a netlist in the application.
2. Set some parameters, notably the current.
3. Run the sizing plan through the CAIRO+ API.
4. Collect the generated `.include` parameter file.
5. Simulate with SPICE, combining that file with the supplied netlists (transistor, differential
   pair, current mirror, and a simple OTA built from these base devices).
6. Compare the computed current with the predicted current.

### Schedule in the slides

From mid-January to mid-May. The slides show familiarisation with Hurricane and Qt, then a
starting point with fixed graphical plugs, a toolbox to add and remove devices, the parameter
window, in-memory devices with the start of the CAIRO+ driver, and then testing and
stabilisation. The defence was planned for the end of April or the start of May.

### What carries over

| Old tool | This design |
| --- | --- |
| Device windows for transistor, mirror, and pair, each in N and P versions | Symbols with variants: one SVG with `nmos` and `pmos` variants |
| Bulk version chosen when a device is dropped | Variant chosen at placement |
| Signals with no direction, renamed in a dialog | Named nets. The core model has no direction field |
| Parameter window with no validation | Parameter schema with types and units, so entries can be checked |
| Export to CAIRO+ | A netlist format and a backend. The CAIRO+ operator sets belong to the format, not the core |
| Manual acceptance test: simulated current against predicted current | Good candidate for an automated test of the first backend |
| No routing and no automatic placement | Same non-goal: layout belongs to Maelstrom's tools. Wires are derived from nets |

## Open questions

1. **Crate placement.** Put the editor in a new crate, in `maelstrom`, or in a separate
   repository? Keeping the core free of GUI dependencies is the main constraint.
2. **SVG rendering.** Which library parses and renders the SVG, and does it allow reading `id`
   and `data-pin` attributes reliably?
3. **First simulator.** Which simulator and dialect should the first backend target? This sets
   the first netlist format and the first set of parameter mappings.
4. **Pin geometry.** Are pin positions taken from the SVG (`cx`, `cy` on the pin element) or
   from the symbol definition? Taking them from the SVG keeps the drawing as the source of truth.
5. **Undo model.** Command-based undo over the core model is the likely choice, but it affects
   how the data model is structured, so it should be decided early.
6. **Legacy behaviour.** Which behaviours of the earlier editor should be reproduced exactly, and
   which were tied to that environment? The features and acceptance procedure are listed in the
   prior-art section above.

## Next steps

1. Confirm the open questions above, especially crate placement and the first simulator.
2. Write the symbol and variant file format as a short specification with one worked example
   (an MOS device with NMOS and PMOS variants).
3. Prototype the SVG variant mechanism in isolation: load one file, hide and show groups, and
   read pin positions.
4. Only then write the netlist format and backend for the first simulator.
