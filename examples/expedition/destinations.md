# Choose a fictional destination

The shore and ridge are adjacent in the sketch, but their direct connection
is blocked. The recorded open chain goes through the distant marsh. One
connection is inferred. The figures start together on the shore. The bell
and fog are separate records, not walking destinations.

From the checkout root, list the choices and inspect the ridge.

```sh
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/destinations.json reachable
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/destinations.json reachable place.b
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/destinations.json map
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/destinations.json card card.b
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/destinations.json reachable --from place.b
```

The last command uses a hypothetical starting point. Check the actual figures
in the map and card views. A zero-step route from the chosen starting point
does not establish that anyone stands there. Use `--json` for complete
individual checks and their evidence.

Check the printed movement action on the departure terrain and mandatory
arrival instructions before deciding. The tool does not calculate affordability
or move figures. For earlier checkpoints, use `--history PATH --checkpoint ID`.
Keep real histories and query output private.
