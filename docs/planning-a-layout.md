# Plan a sensor layout before you buy

`seefi plan-layout` predicts where a radio tomography (RTI) layout can find a standing person, and where it is blind. You need no hardware.

```sh
seefi plan-layout                                   # the default 12-node room
seefi plan-layout --room my-room.json               # your room
seefi plan-layout --room a.json --compare b.json    # two layouts
seefi plan-layout --room my-room.json --suggest     # best place for one more node
```

The room file is the same one `live-rti` uses. X and Y are measured from the middle of the room, in meters:

```json
{
  "width_m": 6.0, "depth_m": 5.0, "height_m": 2.8,
  "partition_y_m": 2.5,
  "nodes": [
    {"id": 0, "x_m": -3.0, "y_m": -2.5, "z_m": 1.15},
    {"id": 1, "x_m":  3.0, "y_m": -2.5, "z_m": 1.15},
    {"id": 2, "x_m":  3.0, "y_m":  2.5, "z_m": 1.15},
    {"id": 3, "x_m": -3.0, "y_m":  2.5, "z_m": 1.15}
  ]
}
```

`partition_y_m` is the position of an inside wall. At 2.5, the edge of this room, it has no effect. **Leave it out and SeeFi assumes the inside wall of its default room.** A room file can describe up to 50 m per side and 32 nodes. Rooms over 12 m are drawn with larger cells.

The map shows `#` where 9 of 10 readings place the person within 0.5 m, `+` where at least half do, `.` where the layout is blind, and `N` for nodes.

## How many nodes?

Nodes spread evenly along the walls of an open 6 × 5 m room, with 0.5 dB of noise per link:

| Nodes | Clear | Partly covered | Blind |
|---:|---:|---:|---:|
| 4 | 3% | 6% | 90% |
| 6 | 9% | 21% | 69% |
| 8 | 38% | 32% | 30% |
| 10 | 64% | 21% | 15% |
| **12** | **80%** | **7%** | **12%** |
| 16 | 86% | 4% | 11% |
| 20 | 87% | 3% | 10% |

Beyond 12 nodes little changes, because what remains blind is mostly the strip along the walls.

## How it works, and what it leaves out

A person is placed every 25 cm and 40 readings are simulated for each place. SeeFi's own solver then tries to find them. The simulated person does not come from that solver's radio model. The loss on each link follows a [curve fitted to 2.4 GHz measurements](https://arxiv.org/abs/1402.7019) by Kaltiokallio, Yiğitler and Jäntti, plus the spread they found around it.

`--noise-db` is the noise of one reading per link after averaging. The default of 0.5 dB suits one second of ESP32 reports. `rti-soak` shows the noise of a real mesh.

- **It is a prediction, not a measurement.** Compared with [real measurements](field-evidence.md), it was close on average and often wrong for a single position.
- One standing person only. Furniture, reflections and body size are not modelled.
- An inside wall adds noise to the links that cross it, and nothing else.
- A blind spot never means that nobody is there.

See also: [Hardware guide](hardware-mesh-guide.md) · [Field evidence](field-evidence.md) · [Roadmap](roadmap.md)
