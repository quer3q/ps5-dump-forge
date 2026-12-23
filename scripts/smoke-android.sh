#!/usr/bin/env bash
# Start the release APK on an emulator (x86-64 with KVM; its image translates ARM) and check that it
# stays up without a crash:
#
#   scripts/smoke-android.sh <API, e.g. 34 or 37.0> <apk> [out-dir]
#
# SMOKE_GPU and SMOKE_IMAGE (google_apis_ps16k: 16 KB pages) pick the emulator's renderer and image.
# Leaves screen.png, picker.png (after a tap on Pick), ui.xml and logcat.txt in the out-dir (default smoke/). Needs ANDROID_HOME.
set -euo pipefail
api=$1 apk=$2 out=${3:-smoke}
pkg=io.github.sarbazipsdel.ps5dumpforge
mkdir -p "$out"
# avdmanager honours XDG_CONFIG_HOME (GitHub sets it), the emulator doesn't.
export ANDROID_AVD_HOME=$HOME/.android/avd
mkdir -p "$ANDROID_AVD_HOME"
export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$(printf '%s\n' "$ANDROID_HOME"/cmdline-tools/*/bin | sort -V | tail -n1):$PATH"
{ yes 2> /dev/null || true; } | sdkmanager --licenses > /dev/null 2>&1 || true
images=$(sdkmanager --list 2> /dev/null | grep -oE "system-images;android-$api;google_apis[a-z0-9_]*;x86_64" | grep -v playstore | sort -u)
echo "images: $images"
image=$(grep -m1 "${SMOKE_IMAGE:-google_apis};" <<< "$images")
[[ -n $image ]] || { echo "no image for $api"; exit 1; }
sdkmanager --install "$image" emulator platform-tools > /dev/null
echo no | avdmanager create avd -n smoke -k "$image" -d pixel_6 --force > /dev/null
# No navigation bar: Android 17's image crashes sampling the colours behind it on a software GPU.
[[ $api == 3[0-6]* ]] || sed -i '/^hw.mainKeys/d; $a hw.mainKeys=yes' "$ANDROID_AVD_HOME/smoke.avd/config.ini"
emulator -avd smoke -no-window -no-audio -no-boot-anim -no-snapshot -gpu "${SMOKE_GPU:-swiftshader_indirect}" -memory 4096 -partition-size 4096 > "$out/emulator.txt" 2>&1 &
emulator=$!
trap 'adb emu kill > /dev/null 2>&1 || true; echo "== emulator"; tail -n 25 "$out/emulator.txt"' EXIT
for _ in {1..60}; do
  kill -0 $emulator 2> /dev/null || { echo "the emulator stopped"; exit 1; }
  [[ $(adb get-state 2> /dev/null) == device ]] && break
  sleep 3
done
df -h / | tail -n1
timeout 420 bash -c 'until [[ $(adb shell getprop sys.boot_completed 2> /dev/null | tr -d "\r") == 1 ]]; do sleep 3; done'
# Android 17's image restarts its system server once after its first boot: wait for a minute of calm.
calm=0
[[ -z ${SMOKE_BUTTONS:-} ]] || timeout 200 bash -c 'until adb shell cmd overlay enable com.android.internal.systemui.navbar.threebutton 2>&1 | tee /dev/stderr | grep -qv .; do sleep 1; [[ $((++n)) -gt 60 ]] && break; done' || true
for _ in {1..60}; do
  if adb shell pm path android 2> /dev/null | grep -q ^package: && adb shell settings get global device_name > /dev/null 2>&1; then
    calm=$((calm + 1))
  else
    calm=0
  fi
  [[ $calm -ge 12 ]] && break
  sleep 5
done
echo "calm: $calm; restarts: $(adb logcat -d -b crash | grep -c 'Cmdline: /system/bin/surfaceflinger' || true)"
echo "ABIs: $(adb shell getprop ro.product.cpu.abilist)"
adb install -r "$apk"
adb shell appops set "$pkg" MANAGE_EXTERNAL_STORAGE allow || true
for p in POST_NOTIFICATIONS ACCESS_LOCAL_NETWORK; do adb shell pm grant "$pkg" "android.permission.$p" 2> /dev/null || true; done
adb logcat -c || true
start() { adb shell am start -W -n "$pkg/.MainActivity" | tee "$out/start.txt"; ! grep -q "^Error" "$out/start.txt"; }
for try in 1 2 3 4; do
  start && break
  # A fresh emulator can still be scanning packages.
  adb shell "am get-current-user; pm list users; pm path $pkg; cmd package query-activities --brief -p $pkg; dumpsys package $pkg | grep -E 'User [0-9]+:|MainActivity' | head" || true
  adb logcat -d | grep -iE "PackageManager|PackageInstaller|ps5dumpforge" | tail -n 15 | cut -c1-250 || true
  [[ $try == 4 ]] && exit 1
  sleep 20
done
sleep 40
adb exec-out screencap -p > "$out/screen.png" || true
adb shell mkdir -p /sdcard/Dumps/PPSA01234-app || true
adb shell input tap 540 670
sleep 8
adb exec-out screencap -p > "$out/picker.png" || true
adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 && adb exec-out cat /sdcard/ui.xml > "$out/ui.xml" || true
adb logcat -d -b main,system,crash,events > "$out/logcat.txt"
adb shell dumpsys package com.google.android.webview | grep -m1 versionName || true
if ! adb shell pidof "$pkg" > /dev/null || grep -qE "FATAL EXCEPTION|Fatal signal.*(dumpforge|ps5)" "$out/logcat.txt"; then
  echo "the app stopped"
  adb shell "dumpsys activity exit-info $pkg" | head -n 40 || true
  exit 1
fi
echo "running after 40 s"
