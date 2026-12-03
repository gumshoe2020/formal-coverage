# rust-src for nixpkgs' rustc, for sizing the standard library with `cargo check -Zbuild-std`:
# library/, the crates.io sources its Cargo.lock pins (vendored, offline) and the commit it
# belongs to (git-commit-hash; formal-coverage refuses it for any other rustc).
{ runCommand, rustc, python3 }:
let
  top = "rustc-${rustc.version}-src";
in
runCommand "rust-src-${rustc.version}" { nativeBuildInputs = [ python3 ]; } ''
  mkdir -p src $out
  tar -xzf ${rustc.unwrapped.src} -C src --strip-components=1 \
    ${top}/library ${top}/vendor ${top}/git-commit-hash ${top}/version
  cp -r src/library src/git-commit-hash src/version $out/
  python3 - src/vendor $out <<'PY'
  import shutil, sys, tomllib
  from pathlib import Path
  vendor, out = Path(sys.argv[1]), Path(sys.argv[2])
  lock = tomllib.loads((out / "library" / "Cargo.lock").read_text())
  for package in lock["package"]:
      if not package.get("source", "").startswith("registry+"):
          continue
      name = f"{package['name']}-{package['version']}"
      source = vendor / name if (vendor / name).is_dir() else vendor / package["name"]
      if not source.is_dir():
          sys.exit(f"rustc source has no vendored {name}")
      shutil.copytree(source, out / "vendor" / name)
  PY
''
