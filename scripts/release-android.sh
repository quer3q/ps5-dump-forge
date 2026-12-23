#!/usr/bin/env bash
# Build the Android release (on GitHub's ubuntu-24.04):
#
#   dist/ps5-dump-forge-<ver>-android-arm64-v8a.apk    64-bit devices (nearly all since 2017)
#   dist/ps5-dump-forge-<ver>-android-armeabi-v7a.apk  32-bit ones
#
# One APK per ABI, minSdk 26 (Android 8.0), targetSdk 37 (Android 17). Checks each: signed, one ABI,
# 16 KB pages (arm64) and the version.
#
# The key: ANDROID_KEYSTORE_BASE64 (a keystore, base64), ANDROID_KEYSTORE_PASSWORD, ANDROID_KEY_ALIAS
# and ANDROID_KEY_PASSWORD (default: the keystore's). Without them a key is made for this build alone:
# Android then refuses the next build as an update of this one (uninstall first). Make a lasting key once:
#
#   keytool -genkeypair -keystore forge.jks -alias forge -keyalg RSA -keysize 4096 -validity 10000
#   base64 -w0 forge.jks    # the ANDROID_KEYSTORE_BASE64 secret; keep forge.jks and its password safe
#
# Needs JDK 17+, the Android SDK (ANDROID_HOME; platform 37, build tools), an NDK (NDK_HOME, else the
# newest r29 there) and Node. DIST_DIR (default <repo>/dist).
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
die() { echo "::error::release-android.sh: $*" >&2; exit 1; }
: "${ANDROID_HOME:?the Android SDK}"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
dist=${DIST_DIR:-$root/dist}
newest() { printf '%s\n' "$@" | sort -V | tail -n1; }
export NDK_HOME=${NDK_HOME:-$(newest "$ANDROID_HOME"/ndk/29.*)}
[[ -d $NDK_HOME ]] || die "no NDK at $NDK_HOME"
tools=$(newest "$ANDROID_HOME"/build-tools/*)
readelf=$(echo "$NDK_HOME"/toolchains/llvm/prebuilt/*/bin/llvm-readelf)

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
export ANDROID_KEYSTORE_PATH=$stage/key.jks
if [[ -n ${ANDROID_KEYSTORE_BASE64:-} ]]; then
  base64 -d <<< "$ANDROID_KEYSTORE_BASE64" > "$ANDROID_KEYSTORE_PATH"
  export ANDROID_KEY_PASSWORD=${ANDROID_KEY_PASSWORD:-$ANDROID_KEYSTORE_PASSWORD}
else
  echo "::warning::No ANDROID_KEYSTORE_BASE64: signed with a key made for this build, which no later build can update."
  ANDROID_KEYSTORE_PASSWORD=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
  export ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_PASSWORD=$ANDROID_KEYSTORE_PASSWORD ANDROID_KEY_ALIAS=forge
  keytool -genkeypair -keystore "$ANDROID_KEYSTORE_PATH" -alias forge -keyalg RSA -keysize 4096 \
    -validity 10000 -dname "CN=PS5 Dump Forge" -storepass:env ANDROID_KEYSTORE_PASSWORD \
    -keypass:env ANDROID_KEY_PASSWORD
fi

rustup target add aarch64-linux-android armv7-linux-androideabi
[[ -d app/node_modules ]] || (cd app && npm ci)
(cd app && npx tauri android build --ci --apk --split-per-abi --target aarch64 armv7)

apks=app/src-tauri/gen/android/app/build/outputs/apk
mkdir -p "$dist"
for pair in arm64:arm64-v8a arm:armeabi-v7a; do
  flavor=${pair%:*} abi=${pair#*:}
  built=$apks/$flavor/release/app-$flavor-release.apk
  [[ -f $built ]] || die "no $built"
  apk=$dist/ps5-dump-forge-$version-android-$abi.apk
  cp "$built" "$apk"
  "$tools/apksigner" verify --min-sdk-version 26 --print-certs "$apk" | grep SHA-256
  badging=$("$tools/aapt2" dump badging "$apk")
  grep -q "versionName='$version'" <<< "$badging" || die "$abi: not version $version"
  grep -qx "native-code: '$abi'" <<< "$badging" || die "$abi: other ABIs inside"
  if [[ $abi == arm64-v8a ]]; then
    unzip -qo "$apk" "lib/$abi/*.so" -d "$stage"
    for so in "$stage/lib/$abi"/*.so; do
      "$readelf" -lW "$so" | awk '$1 == "LOAD" && $NF != "0x4000" { bad = 1 } END { exit bad }' ||
        die "$(basename "$so") isn't aligned for 16 KB pages"
    done
  fi
  ls -l "$apk"
done
