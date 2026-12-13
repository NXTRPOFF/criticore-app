#!/usr/bin/env bash
# Baut die signierte Release-APK für den Early Access (criticore.cc/app).
#   bash android/release.sh
# Ergebnis: target/CritiCore-<version>.apk, dazu Größe und SHA-256 für app_releases.
#
# Warum so umständlich:
# - Mit LTO scheitert der Release-Link unter Windows (dx gibt die Linker-Argumente ohne Backslashes
#   weiter), deshalb CARGO_PROFILE_ANDROID_RELEASE_LTO=false.
# - dx baut auch mit --release nur assembleDebug (debuggable). Deshalb danach assembleRelease im
#   erzeugten Gradle-Projekt und selbst signieren.
# Schlüssel: release.jks und password.txt in $CC_SIGNING_DIR (Standard C:\dev\criticore\criticore-app-signing),
# nie ins Repo. Geht der Schlüssel verloren, lassen sich Updates nicht mehr über die alte App installieren.
set -euo pipefail
cd "$(dirname "$0")/.."

SDK="${ANDROID_HOME:-C:/dev/android-sdk}"
export ANDROID_HOME="$SDK" ANDROID_SDK_ROOT="$SDK"
export NDK_HOME="${NDK_HOME:-$SDK/ndk/29.0.14206865}" ANDROID_NDK_HOME="${NDK_HOME:-$SDK/ndk/29.0.14206865}"
export CARGO_PROFILE_ANDROID_RELEASE_LTO=false
SIGN="${CC_SIGNING_DIR:-C:/dev/criticore/criticore-app-signing}"
BT="$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)"
VERSION="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)"/\1/')"
GRADLE="target/dx/criticore/release/android/app"
OUT="target/CritiCore-$VERSION.apk"

[ -f "$SIGN/release.jks" ] && [ -f "$SIGN/password.txt" ] || { echo "Schlüssel fehlt in $SIGN" >&2; exit 1; }

# Zweimal: build.rs kopiert MainActivity und res erst nach dem ersten Erzeugen des Gradle-Projekts
dx build --platform android --target aarch64-linux-android --release
dx build --platform android --target aarch64-linux-android --release

(cd "$GRADLE" && ./gradlew.bat assembleRelease --console=plain -q)

APK="$GRADLE/app/build/outputs/apk/release"
"$BT/zipalign.exe" -f -p 4 "$APK/app-release-unsigned.apk" "$APK/aligned.apk"
cmd //c "$(cygpath -w "$BT/apksigner.bat") sign --ks $(cygpath -w "$SIGN/release.jks") --ks-key-alias criticore --ks-pass file:$(cygpath -w "$SIGN/password.txt") --out $(cygpath -w "$OUT") $(cygpath -w "$APK/aligned.apk")"
cmd //c "$(cygpath -w "$BT/apksigner.bat") verify $(cygpath -w "$OUT")"

echo "APK:     $OUT"
echo "Version: $VERSION"
echo "Größe:   $(stat -c %s "$OUT")"
echo "SHA-256: $(sha256sum "$OUT" | cut -d' ' -f1)"
