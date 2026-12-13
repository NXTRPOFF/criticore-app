#!/usr/bin/env bash
# Erzeugt die Android-Icons in android/res aus android/icon-source.webp (braucht ffmpeg).
# - cc_launcher: App-Icon. Für den adaptiven Rahmen (108dp, sichtbar etwa 72dp) wird das Bild
#   auf 80 % verkleinert und der Rand mit den Randfarben aufgefüllt, damit Logo und ®-Kreis
#   in keiner Maske (Kreis, Squircle) abgeschnitten werden.
# - cc_notify: kleines Benachrichtigungs-Symbol, nur die Logo-Form weiß auf transparent.
# Aufruf aus dem Repo-Ordner: bash android/make-icons.sh
set -euo pipefail
cd "$(dirname "$0")"
SRC=icon-source.webp
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

ffmpeg -loglevel error -y -i "$SRC" -vf "scale=1600:1600:flags=lanczos,pad=2000:2000:200:200,fillborders=left=200:right=200:top=200:bottom=200:mode=smear" "$TMP/full.png"

declare -A DENS=([mdpi]=1 [hdpi]=1.5 [xhdpi]=2 [xxhdpi]=3 [xxxhdpi]=4)
for d in "${!DENS[@]}"; do
  k=${DENS[$d]}
  big=$(awk "BEGIN{printf \"%d\", 108*$k}")
  legacy=$(awk "BEGIN{printf \"%d\", 48*$k}")
  note=$(awk "BEGIN{printf \"%d\", 24*$k}")
  inner=$(awk "BEGIN{printf \"%d\", 24*$k*0.92}")
  mkdir -p "res/mipmap-$d" "res/drawable-$d"
  ffmpeg -loglevel error -y -i "$TMP/full.png" -vf "scale=$big:$big:flags=lanczos" "res/mipmap-$d/cc_launcher_bg.png"
  ffmpeg -loglevel error -y -i "$TMP/full.png" -vf "scale=$legacy:$legacy:flags=lanczos" "res/mipmap-$d/cc_launcher.png"
  # Logo ohne ®-Kreis ausschneiden, helle Fläche als Maske, weiß einfärben
  ffmpeg -loglevel error -y -i "$SRC" -filter_complex \
    "[0]crop=905:905:500:560,format=gray,lut=y='if(gt(val\,130)\,255\,0)',scale=$inner:$inner:flags=area,pad=$note:$note:(ow-iw)/2:(oh-ih)/2:black[m];color=white:s=${note}x${note},format=rgba[w];[w][m]alphamerge,format=rgba" \
    -frames:v 1 "res/drawable-$d/cc_notify.png"
done

ffmpeg -loglevel error -y -i "$SRC" -vf "scale=512:512:flags=lanczos" ../assets/icon.png
echo "Icons in android/res erzeugt"
