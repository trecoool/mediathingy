#!/bin/bash
# build.sh [test] [deb] [apk]: the jobs of .github/workflows on this computer, all of them by default.
# Works on a copy in the cache: nothing is built in the project. The packages end in its "out" folder.
# Needs Rust, tauri-cli, libwebkit2gtk-4.1-dev; for the APK, a JDK 17 and Android's SDK and NDK.
set -e
cd "$(dirname "$0")/.."
SRC=$PWD COPY=${XDG_CACHE_HOME:-$HOME/.cache}/mediathingy/build
export PATH="$HOME/.cargo/bin:$PATH" ANDROID_HOME=${ANDROID_HOME:-$HOME/Android/Sdk}
export NDK_HOME=${NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/*/ 2>/dev/null | sort -V | tail -1)}
mkdir -p "$COPY/out"
# What git ignores is left out, and stays in the copy.
rsync -a --delete --exclude=.git --exclude=/out --filter=':- .gitignore' ./ "$COPY/"
cd "$COPY"

run_test() {
  (cd core && cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked)
  (cd src-tauri && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked)
}

run_deb() {
  rm -rf src-tauri/target/release/bundle
  cargo tauri build --ci --bundles deb -- --locked
  cp src-tauri/target/release/bundle/deb/*.deb out/mediathingy.deb
}

# Signed with the key of private/, which has to be there.
run_apk() {
  local keys=src-tauri/gen/android/keystore.properties apks=src-tauri/gen/android/app/build/outputs/apk
  trap "rm -f '$COPY/$keys'" EXIT
  (umask 077; printf 'keyAlias=mediathingy\npassword=%s\nstoreFile=%s\n' "$(cat "$SRC/private/password.txt")" "$SRC/private/release.p12" > $keys)
  rm -rf $apks
  cargo tauri android build --ci --apk --target aarch64 -- --locked
  cp "$(find $apks -name '*release.apk')" out/mediathingy.apk
  "$(ls -d "$ANDROID_HOME"/build-tools/*/ | sort -V | tail -1)apksigner" verify --print-certs out/mediathingy.apk | grep SHA-256
}

for job in "${@:-test deb apk}"; do for one in $job; do "run_$one"; done; done
ls -l "$COPY/out"
