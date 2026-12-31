# Development

The app is written in Rust with [GPUI Kit](https://crates.io/crates/gpui-kit).

```sh
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
```

On Debian and Ubuntu, install these first:

```sh
sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev \
  libfontconfig-dev libfreetype-dev libvulkan-dev
```

## Code shared with the website

Some logic is ported from the
[website](https://github.com/wormholesystems/wormholesystems) and has to change with it:

| Here | Website |
| --- | --- |
| `src/scan.rs` | `parseScan` in `frontend/src/lib/map/signatures.ts` |
| `src/jump.rs` | the jump prompt; its header lists the functions |
| `src/sigs.rs` | `type-search.ts` and `open-holes.ts` in `frontend/src/lib/signatures/` |
| `src/theme.rs` | the class, signature and connection colors |
| `assets/translations.json` | `frontend/src/lib/signatures/translations.json`, compared weekly by CI |

Aliases and bookmark names come from the server.

## Killmails

Fittings come from [zkill-mirror](https://github.com/NicolasKion/zkill-mirror) at
api.killmail.space, and from zKillboard when the mirror cannot answer. Set `KILLMAILS_URL` to
use another mirror.

## Releasing

Bump `version` in `Cargo.toml`, merge, then tag that commit:

```sh
git tag v1.2.3 && git push origin v1.2.3
```

The tag has to match the version. A version such as `1.2.3-alpha.1` is published as a
pre-release, which only pre-release builds are offered.

CI builds, signs and publishes the packages with a `latest.json`, which the app reads to update
itself. Updates are signed with `DESKTOP_UPDATER_PRIVATE_KEY` and checked against
`DESKTOP_UPDATER_PUBKEY`, which is compiled in. If the private key is lost, installed apps can
no longer update.

Versions up to 0.9.0 look for updates in wormholesystems/wormholesystems. They find this
repository through the `desktop-v0.10.0` release there, so it must not be deleted.
