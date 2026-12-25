#!/bin/sh
# Tests that screamer-play hands launcher.cfg's scaler to gamescope (-F), for
# every scaler, and the race size (-w/-h): sh linux/tests/scaler.sh
set -u
unset GAMESCOPE_WAYLAND_DISPLAY DRI_PRIME __NV_PRIME_RENDER_OFFLOAD
HERE=$(dirname "$(readlink -f "$0")")
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export SCREAMER_WAIT=1
. "$HERE/lib/isolate.sh"
CFGDIR=$HOME/.config/screamer-launcher
mkdir -p "$CFGDIR"
printf '#!/bin/sh\nexit 0\n' > "$T/ScreamerLauncher"
chmod +x "$T/ScreamerLauncher"

fake_gs() { return 0; }
fake_launch() { echo "$*" > "$T/ran"; }
SCREAMER_SCREEN=2560x1600 SCREAMER_LAUNCHER=$T/ScreamerLauncher \
  REA_FUNCTIONS_ONLY=1 REA_PLAY_HERE=$HERE/.. . "$HERE/../screamer-play"
REA_TEST=1 REA_GAMESCOPE_CHECK=fake_gs REA_LAUNCH_CMD=fake_launch REA_SYSFS=$T/nosys
REA_GPU=
fails=0
# SCREAMER_LAUNCHER and SCREAMER_SCREEN reach the library; the settings live
# in the state folder.
[ "$REA_EXE" = "$T/ScreamerLauncher" ] && [ "$REA_SCREEN" = 2560x1600 ] \
  && [ "$REA_CFG" = "$CFGDIR/launcher.cfg" ] && echo "ok   environment and paths" \
  || { echo "FAIL environment: $REA_EXE $REA_SCREEN $REA_CFG"; fails=$((fails + 1)); }
# Windowed by default (`fullscreen = off` or unset): gamescope is skipped so
# DOSBox opens a resizable desktop window (#3).
printf 'resolution = 2560x1440\nscaler = fsr\n' > "$CFGDIR/launcher.cfg"
rea_start > /dev/null
case "$(cat "$T/ran")" in
  *gamescope*) echo "FAIL windowed default should skip gamescope: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
  *"sh $REA_INNER $T/ScreamerLauncher --no-window --linux"*) echo "ok   windowed default skips gamescope" ;;
  *) echo "FAIL windowed default: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
esac
printf 'resolution = 2560x1440\nfullscreen = off\nscaler = fsr\n' > "$CFGDIR/launcher.cfg"
rea_start > /dev/null
case "$(cat "$T/ran")" in
  *gamescope*) echo "FAIL fullscreen=off should skip gamescope: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
  *"sh $REA_INNER $T/ScreamerLauncher --no-window --linux"*) echo "ok   fullscreen = off skips gamescope" ;;
  *) echo "FAIL fullscreen=off: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
esac

for scaler in nearest pixel fsr linear; do
  printf 'resolution = 1920x1080\nfullscreen = on\nscaler = %s\n' "$scaler" > "$CFGDIR/launcher.cfg"
  rea_start > /dev/null
  case "$(cat "$T/ran")" in
    *"gamescope -w 1920 -h 1080 -f -S fit -F $scaler -- sh $REA_INNER $T/ScreamerLauncher --no-window --linux"*) echo "ok   $scaler" ;;
    *) echo "FAIL $scaler: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
  esac
done
printf 'resolution = 1920x1080\nfullscreen = on\n' > "$CFGDIR/launcher.cfg"
rea_start > /dev/null
case "$(cat "$T/ran")" in *"-F fsr --"*) echo "ok   default is fsr" ;; *) echo "FAIL default"; fails=$((fails + 1)) ;; esac
printf 'resolution = 1920x1080\nfullscreen = on\nscaler = sharpest\n' > "$CFGDIR/launcher.cfg"
rea_start > /dev/null
case "$(cat "$T/ran")" in *"-F fsr --"*) echo "ok   an unknown scaler is fsr" ;; *) echo "FAIL unknown scaler"; fails=$((fails + 1)) ;; esac
# One-run flags: --scaler, --resolution and --fullscreen win over launcher.cfg
# for that run (both spellings), reach the launcher too (as `--flag value`, SDK
# v0.3.2), and launcher.cfg is unchanged; the next plain run is back to
# launcher.cfg.
printf 'resolution = 1920x1080\nfullscreen = off\nscaler = fsr\n' > "$CFGDIR/launcher.cfg"
cp "$CFGDIR/launcher.cfg" "$T/cfg.before"
rea_start --fullscreen on --scaler pixel --resolution=1280x720 > /dev/null
case "$(cat "$T/ran")" in
  *"gamescope -w 1280 -h 720 -f -S fit -F pixel --"*"--no-window --linux --fullscreen on --scaler pixel --resolution 1280x720"*)
    echo "ok   one-run --fullscreen, --scaler and --resolution" ;;
  *) echo "FAIL one-run flags: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
esac
cmp -s "$CFGDIR/launcher.cfg" "$T/cfg.before" && echo "ok   launcher.cfg unchanged by one-run flags" \
  || { echo "FAIL launcher.cfg changed"; fails=$((fails + 1)); }
rea_start > /dev/null
case "$(cat "$T/ran")" in
  *gamescope*) echo "FAIL plain run after one-run should return to fullscreen=off: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
  *"sh $REA_INNER $T/ScreamerLauncher --no-window --linux"*) echo "ok   a plain run reads launcher.cfg again" ;;
  *) echo "FAIL after one-run: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
esac
# The race size: WIDTHxHEIGHT as written (any case/spacing); fullscreen is
# the screen's size (even without fullscreen = on); original and anything else
# keep 1920x1080.
size_case() {  # resolution, screen, expected "-w W -h H"
  if [ "$1" = fullscreen ]; then
    printf 'resolution = %s\nscaler = fsr\n' "$1" > "$CFGDIR/launcher.cfg"
  else
    printf 'resolution = %s\nfullscreen = on\nscaler = fsr\n' "$1" > "$CFGDIR/launcher.cfg"
  fi
  REA_SCREEN=$2 rea_start > /dev/null
  case "$(cat "$T/ran")" in
    *"gamescope $3 -f "*) echo "ok   size '$1' (screen '$2')" ;;
    *) echo "FAIL size '$1' (screen '$2'): $(cat "$T/ran")"; fails=$((fails + 1)) ;;
  esac
}
size_case 2560x1440 "" "-w 2560 -h 1440"
size_case " 3840X2160" "" "-w 3840 -h 2160"
size_case fullscreen 2560x1600 "-w 2560 -h 1600"
size_case fullscreen bogus "-w 1920 -h 1080"
size_case original 2560x1600 "-w 1920 -h 1080"
size_case 1920x "" "-w 1920 -h 1080"
size_case abc "" "-w 1920 -h 1080"
size_case 0x0 "" "-w 1920 -h 1080"
size_case 0x1080 "" "-w 1920 -h 1080"
size_case 01280x0800 "" "-w 1280 -h 800"
size_case fullscreen 0x0 "-w 1920 -h 1080"
# Looks (REA_LOOK_SIZES): the file's resolution wins over its look; a
# one-run --look wins over the file's resolution; --resolution over both.
look_case() {  # launcher.cfg text, run flags, expected "-w W -h H"
  printf 'fullscreen = on\n'"$1" > "$CFGDIR/launcher.cfg"
  # shellcheck disable=SC2086
  rea_start $2 > /dev/null
  case "$(cat "$T/ran")" in
    *"gamescope $3 -f "*"--no-window --linux${2:+ $2}") echo "ok   look: '$1' $2" ;;
    *) echo "FAIL look '$1' $2: $(cat "$T/ran")"; fails=$((fails + 1)) ;;
  esac
}
look_case 'look = steam_deck\n' "" "-w 1280 -h 800"
look_case 'look = enhanced\n' "" "-w 1920 -h 1080"
look_case 'look = original\n' "" "-w 1920 -h 1080"
look_case 'look = steam_deck\nresolution = 2560x1440\n' "" "-w 2560 -h 1440"
look_case 'look = enhanced\nresolution = 1920x1080\n' "--look steam_deck" "-w 1280 -h 800"
look_case 'look = enhanced\n' "--look steam_deck --resolution 1280x720" "-w 1280 -h 720"
real_dirs_untouched || fails=$((fails + 1))
[ "$fails" = 0 ] && echo "all passed" || { echo "$fails failed"; exit 1; }
