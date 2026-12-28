# Security

## Report a problem

Please don't open a public issue. Report it privately under
[Security](https://github.com/thisiskurubaran/Hopdrop/security/advisories/new), or write to
thisiskurubaran@gmail.com, with:

- what an attacker could do,
- the steps to reproduce it,
- the version and the devices.

You will get an answer as soon as possible. Please allow time for a fix before you
publish the details. If you like, you will be named in the changelog.

## Versions

Only the newest version gets fixes. Today that is 0.1.1.

## What to expect

- Connections between Hopdrop apps are encrypted from end to end. Relay servers
  cannot read what passes through them.
- Every file sent between Hopdrop apps is checked against its BLAKE3 hash.
- A nearby device can call itself anything. Pair by code when that matters.
- A paired device stays paired until you remove it. Until then it can also take what
  you offer with a code to someone else.
- Received programs are marked on Mac and Windows, so that the system can warn before
  opening them.
- Web links are plain HTTP unless "Encrypt" is on. Others on the network could then
  read the PIN and the files.
- Hopdrop's security has not been reviewed by an outside expert.

These known limits are not security bugs. Ways around them are.
