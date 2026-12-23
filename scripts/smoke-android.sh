#!/usr/bin/env bash
# Use the release APK on an emulator (x86-64 with KVM; its image translates ARM) as a person would:
# start it, pick a game folder, build it, go Home with the screen off while the job runs, and come back.
#
#   scripts/smoke-android.sh <API, e.g. 34 or 37.0> <apk> [out-dir]
#
# SMOKE_GPU and SMOKE_IMAGE (google_apis_ps16k: 16 KB pages) pick the emulator's renderer and image.
# Leaves its screenshots, ui.xml and logcat.txt in the out-dir (default smoke/). Needs ANDROID_HOME and
# python3.
set -euo pipefail
api=$1 apk=$2 out=${3:-smoke}
pkg=io.github.sarbazipsdel.ps5dumpforge
mkdir -p "$out"
# A device that stopped answering ends its command, not the whole run's time.
adb() { timeout -k 5 180 adb "$@"; }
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
# Android 17's x86-64 image aborts (mapper.ranchu, hasReadColorBufferDma) each time the system takes a picture
# of the screen, as on the way Home, unless the emulator offers these two.
features=()
[[ $api == 3[0-6]* ]] || features=(-feature GLDirectMem,HasSharedSlotsHostMemoryAllocator)
emulator -avd smoke -no-window -no-audio -no-boot-anim -no-snapshot -gpu "${SMOKE_GPU:-swiftshader_indirect}" -memory 4096 -partition-size 4096 "${features[@]}" > "$out/emulator.txt" 2>&1 &
emulator=$!
logs() { adb logcat -d -b main,system,crash,events > "$out/logcat.txt" 2> /dev/null || true; }
trap 'logs; adb emu kill > /dev/null 2>&1 || true; echo "== emulator"; tail -n 25 "$out/emulator.txt"' EXIT
for _ in {1..60}; do
  kill -0 $emulator 2> /dev/null || { echo "the emulator stopped"; exit 1; }
  [[ $(adb get-state 2> /dev/null) == device ]] && break
  sleep 3
done
df -h / | tail -n1
timeout 420 bash -c 'until [[ $(adb shell getprop sys.boot_completed 2> /dev/null | tr -d "\r") == 1 ]]; do sleep 3; done'
# Android 17's image restarts its system server once after its first boot: wait for a minute of calm.
calm=0
# The software GPU crashes Android 17's compositor when it samples the colours behind the gesture bar:
# navigation buttons instead, set in the moments between its restarts and kept.
if [[ $api != 3[0-6]* ]]; then
  for _ in {1..60}; do
    said=$(adb shell cmd overlay enable com.android.internal.systemui.navbar.threebutton 2>&1) && [[ -z $said ]] && break
    sleep 1
  done
fi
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
# A game with ${SMOKE_MIB:-600} MiB that don't compress, so its job outlives the way Home.
game=$(mktemp -d)/PPSA01234-app
mkdir -p "$game/sce_sys" "$game/data"
printf '\177ELF fake eboot' > "$game/eboot.bin"
echo '{"titleId":"PPSA01234","contentId":"UP0000-PPSA01234_00-TESTTESTTESTTEST"}' > "$game/sce_sys/param.json"
head -c $((${SMOKE_MIB:-600} << 20)) /dev/urandom > "$game/data/big.bin"
adb shell mkdir -p /sdcard/Dumps
adb push "$game" /sdcard/Dumps/ | tail -n1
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
fail() {
  echo "FAILED: $*"
  if ! kill -0 $emulator 2> /dev/null || [[ $(adb get-state 2> /dev/null) != device ]]; then
    # Nothing an app can do: the emulator itself is gone.
    kill $emulator 2> /dev/null || true
    local code=0
    wait $emulator || code=$?
    echo "the emulator ended: $code"
    sudo -n dmesg 2> /dev/null | tail -n 5 || true
    command adb kill-server || true
    [[ ${SMOKE_TRY:-1} -lt 3 ]] && SMOKE_TRY=$((${SMOKE_TRY:-1} + 1)) exec bash "$0" "$api" "$apk" "$out"
    exit 1
  fi
  adb logcat -d -b crash | grep -E "Cmdline|signal|Abort|FATAL|Process:" | tail -n 12 | cut -c1-250 || true
  shot failed
  dump && texts
  adb shell pidof "$pkg" || echo "the app stopped"
  adb shell "dumpsys activity exit-info $pkg" | head -n 40 || true
  adb shell ls -lR /sdcard/Dumps | head -n 30 || true
  logs
  exit 1
}
shot() { adb exec-out screencap -p > "$out/$1.png" || true; }
# The page's texts and where they are; the WebView builds its tree only once something asks for it.
dump() { rm -f "$out/ui.xml"; adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 && adb exec-out cat /sdcard/ui.xml > "$out/ui.xml"; }
texts() { python3 - "$out/ui.xml" << 'EOF'
import re, sys
print("on screen:", re.findall(r'(?:text|content-desc)="([^"]+)"', open(sys.argv[1], encoding="utf-8").read()))
EOF
}
# find <regex>: the centre of the last enabled node whose whole text or label matches.
find_text() { python3 - "$out/ui.xml" "$1" << 'EOF'
import re, sys, xml.etree.ElementTree as E
hit = None
for n in E.parse(sys.argv[1]).iter("node"):
    if n.get("enabled") == "true" and any(re.fullmatch(sys.argv[2], (n.get(k) or "").strip()) for k in ("text", "content-desc")):
        x, y, r, b = map(int, re.findall(r"-?\d+", n.get("bounds")))
        if r > x and b > y:
            hit = f"{(x + r) // 2} {(y + b) // 2}"
print(hit or "")
EOF
}
tap() {
  local at=
  for _ in {1..15}; do
    dump && at=$(find_text "$1") && [[ -n $at ]] && break
    sleep 2
  done
  [[ -n $at ]] || fail "no \"$1\" to tap"
  echo "tap $1 ($at)"
  # shellcheck disable=SC2086
  adb shell input tap $at
  sleep 2
}
service() { adb shell dumpsys activity services "$pkg" | grep -c 'isForeground=true' || true; }

sleep 15
shot start
# Play Services update and restart at any time; Android kills what depends on their providers with them.
# A new emulator's Play Services update themselves, perhaps before the app let go of them (MainActivity).
adb shell pidof "$pkg" > /dev/null || { echo "stopped in its first seconds; again"; start; sleep 15; }
pid=$(adb shell pidof "$pkg") || fail "the app stopped"
adb shell 'su 0 kill -9 $(pidof com.google.android.gms.persistent com.google.android.gms)' || true
sleep 5
[[ $(adb shell pidof "$pkg") == "$pid" ]] || fail "the app died with Play Services"
tap 'Pick'
tap '/storage/emulated/0.*'
tap 'Dumps'
tap 'PPSA01234-app'
shot picker
tap 'Choose this folder'
sleep 4
shot source
dump && texts
tap 'Build'
sleep 3
shot job
[[ $(service) -ge 1 ]] || fail "no foreground service while the job runs"
adb shell input keyevent KEYCODE_HOME
adb shell input keyevent KEYCODE_SLEEP
done=
for _ in {1..100}; do
  files=$(adb shell ls /sdcard/Dumps 2>&1) || echo "ls: $files"
  if grep -q 'PPSA01234.*\.' <<< "$files" && ! grep -q '\.part' <<< "$files"; then done=1; break; fi
  adb shell pidof "$pkg" > /dev/null || fail "the app stopped during the job"
  sleep 3
done
[[ -n $done ]] || fail "the job didn't finish"
sleep 8
[[ $(service) == 0 ]] || fail "the foreground service outlived the job"
adb shell ls -l /sdcard/Dumps
adb shell input keyevent KEYCODE_WAKEUP
adb shell wm dismiss-keyguard || true
sleep 2
start
sleep 4
shot done
dump || fail "the page can't be read after the job"
texts
grep -q '\.pkg is done' "$out/ui.xml" || fail "the page doesn't say the job is done"
# Android may destroy a hidden activity and make it again.
pid=$(adb shell pidof "$pkg")
adb shell settings put global always_finish_activities 1
adb shell input keyevent KEYCODE_HOME
sleep 4
start
sleep 8
shot again
again=$(adb shell pidof "$pkg") || fail "the app didn't come back"
echo "process: $pid, then $again"
dump || fail "the page can't be read after the return"
texts
[[ -n $(find_text 'Pick|Build|Convert.*') ]] || fail "blank after Android destroyed the hidden activity"
logs
adb shell dumpsys package com.google.android.webview | grep -m1 versionName || true
if grep -qE "FATAL EXCEPTION|Fatal signal.*(dumpforge|ps5)" "$out/logcat.txt"; then fail "a crash in the log"; fi
echo "passed"
