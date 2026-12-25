# acme-fishing

A third-party [MineWorld](https://github.com/yuema137/MineWorld) **System Pack**: fishing.

A place whose file has a `fishing:` section is a fishing spot. A person standing there who can carry
one more is offered `fish`; after the spot's minutes the catch comes into their holdings — unless they
walked away. Written only against MineWorld's published crates, in its own repository, as the proof
that a pack does not have to live inside the framework.

```yaml
# places/lake.yaml
fishing:
  catch: fish      # an item key
  minutes: 60      # 30 to 240
```

## Install it into a MineWorld build

Two lines in MineWorld's `systems/installed/`, then a rebuild:

```text
Cargo.toml    acme-fishing = { git = "https://github.com/yuema137/mineworld-pack-fishing", rev = "<commit>" }
src/lib.rs    Fishing => acme_fishing::FishingSystem,
```

A world enables it with `fishing` in `systems:` and requires it with `acme-fishing: "^0.1"` in
`requires:`. The rules are MineWorld's
[`docs/MODULE_SPEC.md` §3.2](https://github.com/yuema137/MineWorld/blob/main/docs/MODULE_SPEC.md).

## Develop

```sh
cargo test        # fetches MineWorld at the commit pinned in Cargo.toml's [patch]
```

Against a local MineWorld checkout instead, pass `--config 'patch.crates-io.<crate>.path="…"'` for each
patched crate. MITNC-1.0 licensed.
