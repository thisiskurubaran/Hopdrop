#!/bin/sh
# Build the Android app for Google Play, signed with your upload key, into apps/.
# The first run makes the key. You choose its password, and it is never written down here.
set -eu
cd "$(dirname "$0")"

export JAVA_HOME="${JAVA_HOME:-/Applications/Android Studio.app/Contents/jbr/Contents/Home}"
key="${HOPDROP_KEY:-$HOME/Hopdrop-signing/upload-key.jks}"
bundle=android/app/build/outputs/bundle/release/app-release.aab
signed=apps/Hopdrop-android.aab

echo "Building the release bundle…"
(cd android && ./gradlew -q :app:bundleRelease)

if [ ! -f "$key" ]; then
    mkdir -p "$(dirname "$key")"
    chmod 700 "$(dirname "$key")"
    echo
    echo "Now your upload key is made. Choose a password with at least 6 characters."
    echo "Nothing shows while you type."
    "$JAVA_HOME/bin/keytool" -genkeypair -keystore "$key" -alias upload \
        -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Hopdrop"
    chmod 600 "$key"
fi

echo
echo "Signing. Type the password of your key."
mkdir -p apps
rm -f "$signed"
"$JAVA_HOME/bin/jarsigner" -keystore "$key" -sigalg SHA256withRSA -digestalg SHA-256 \
    -signedjar "$signed.part" "$bundle" upload > apps/signing.log || {
    cat apps/signing.log
    rm -f "$signed.part" apps/signing.log
    echo "Not signed. Run this again." >&2
    exit 1
}
rm -f apps/signing.log
"$JAVA_HOME/bin/jarsigner" -verify "$signed.part" >/dev/null
mv "$signed.part" "$signed"

echo
echo "Done: $signed"
echo "Back up $key and its password. Every update needs them."
