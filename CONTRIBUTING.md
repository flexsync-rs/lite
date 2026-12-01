# Contributing and Maintaining

## compiling and tests

- `+FULL`
  ```bash
  cd version_full/
  cargo +stable test --no-default-features
  ```
- `+LITE` (it _can't_ link/run/test - so we run `cargo check` only)
  ```bash
  cd version_lite/
  cargo +nightly check --tests --no-default-features --features lite_on_nightly
  ```
- `+NIGHTLY`
  ```bash
  cd version_nightly/
  cargo +nightly test --no-default-features
  ```

## publishing and yanking

The sequence of both publishing and yanking matters. It does _not_ follow
the (trivial) version ordering.

_Never_ allow a `+LITE` version to be the highest published one. That would
break full functionality for `nightly` users. Unless they choose
`features=["lite_on_nightly"]`, they expect full functionality (from a
`+NIGHTLY` version). But if (accidentally) a `+LITE` version is the highest,
dependents resolve to it automatically _even_ without
`features=["lite_on_nightly"]`!

Aim for `+NIGHTLY` to be the _highest_ published version. Otherwise it is _OK_
for `+FULL` to be the highest.

### publishing to crates.io

Publish in this order:

1. `+FULL` - before any of the other two, so that users can start using the new
   version (on both `stable` _and_ `nightly`).
2. `+NIGHTLY` - always before a respective `+LITE`, so that any `nightly` users
   get full functionality at any time (unless they specifically request
   `features=["lite_on_nightly"]`).
3. `+LITE` - but only _after_ the respective `+NIGHTLY` has been published. Even
   though this is _published_ after `+NIGHTLY`, this actual versions must be
   _lower_ than its respective `+NIGHTLY`.

Use

```bash
# on +FULL, and +NIGHTLY:
cargo publish --no-default-features

# on +LITE:
cargo publish --no-default-features --features lite_on_nightly
```

because we intentionally make the build fail unless all consumers set
`default-features=false` (and on `+LITE` versions we make the build fail unless
feature `lite_on_nightly` is enabled).

### yanking

#### before yanking

Before yanking any `+LITE` version and then its respective `+NIGHTLY` version, create a temporary dummy dependent crate. Extract the `checksum` from that dependent's `Cargo.lock`, and prepend it to <CARGO_LOCK_CHECKSUMS.md>.

#### actual yanking

Yank in the order reverse to publishing:

1. `+LITE` - _before_ yanking any of the following:
2. `+NIGHTLY` - but only _after_ the respective `+LITE` has been yanked.
3. `+FULL` - after both previous. Only if needed (of course).

## TODO

```bash
cmp -l version_full/Cargo.toml version_lite/Cargo.toml | gawk '{printf "@%04d: %c -> %c\n", $1, strtonum(0$2), strtonum(0$3)}'
```

```bash
 git diff --no-index --word-diff=color --word-diff-regex=. version_full/Cargo.toml version_lite/Cargo.toml
 ```
