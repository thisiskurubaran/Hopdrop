#!/bin/sh
# Run the iPhone and iPad UI tests in a simulator, with the command line as the partner.
# usage: test-phone.sh [simulator name], such as "iPad Pro 11-inch (M5)"
set -eu
cd "$(dirname "$0")"
cargo build -p hopdrop
work=$(mktemp -d)
head -c 20000000 /dev/urandom > "$work/fromcli.bin"
echo "not wanted" > "$work/note.txt"
cp brand/hopdrop-icon-1024.png "$work/picture.png"

export HOPDROP_NAME="Test Partner"
# Keep offering a file, because the tests start at an unknown time.
( while :; do
    HOPDROP_HOME="$work/a" target/debug/hopdrop --local-only send "$work/fromcli.bin" "$work/note.txt" "$work/picture.png" --to "Test iPhone" && break
    sleep 1
  done ) > "$work/send.log" 2>&1 &
sender=$!
finish() {
    status=$?
    for job in $sender ${partner:-}; do
        pkill -P $job 2>/dev/null || true
        kill $job 2>/dev/null || true
    done
    rm -rf "$work"
    exit $status
}
trap finish EXIT

run() {
    xcodebuild test-without-building -project apple/Hopdrop.xcodeproj -scheme Hopdrop -configuration Release \
        -destination "platform=iOS Simulator,name=${name}" -derivedDataPath apple/build \
        -resultBundlePath "apple/build/results-$1.xcresult" $2 -quiet
}
name="${1:-iPhone 17}"
rm -rf apple/build/results-*.xcresult
(cd apple && xcodegen --quiet)
xcodebuild build-for-testing -project apple/Hopdrop.xcodeproj -scheme Hopdrop -configuration Release \
    -destination "platform=iOS Simulator,name=${name}" -derivedDataPath apple/build -quiet
# Otherwise it stops after the first tests.
xcrun simctl bootstatus "$name" -b > /dev/null
one=HopdropTests/PhoneTests/testReceivesAfterAccepting
run receive "-only-testing:$one"
echo "ok: receives only what was chosen, renamed, with pictures in Photos"
pkill -P $sender 2>/dev/null || true; kill $sender 2>/dev/null || true

# Pair nothing: a terminal is needed to accept, so give the partners one.
listen() {
    # exec, so that stopping the job stops the partner too.
    HOPDROP_NAME="$1" HOPDROP_HOME="$work/$2" exec python3 -I -c '
import os, pty, sys
def read(fd):
    data = os.read(fd, 4096)
    if b"[y/N]" in data: os.write(fd, b"y\n")
    return data
pty.spawn(sys.argv[1:], read)' target/debug/hopdrop --local-only receive --to "$work/in" \
        ${3:-} > "$work/$2.log" 2>&1 < /dev/null
}
listen "Test Partner" b &
partner=$!
listen "Second Partner" c &
partner="$partner $!"
listen "Guarded Partner" d --pin=2468 &
partner="$partner $!"
# Otherwise the question about the camera covers the tests that follow it.
xcrun simctl bootstatus "$name" -b > /dev/null
xcrun simctl privacy "$name" grant camera app.hopdrop.in
run rest "-skip-testing:$one"
sleep 1
grep -q "hello from the phone" "$work/b.log" && grep -q "straight to you" "$work/b.log"
grep -q "to both of you" "$work/b.log" && grep -q "to both of you" "$work/c.log"
grep -q "needs a PIN" "$work/d.log"
echo "ok: sends to one and several, shares codes and links, edits, favorites, share sheet,"
echo "    receives through a link, asks for a PIN, changes the settings"
