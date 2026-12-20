#!/bin/sh
# Stamps each local stylesheet, boot.js and the icons in index.html with a hash of its contents (?v=...),
# so phones fetch the new file after a change instead of showing a cached copy. Run after editing them.
cd "$(dirname "$0")"
for f in styles/tokens.css styles/app.css styles/minimal.css styles/swiss.css boot.js icons/icon-192.png icons/icon-180.png; do
  h=$(sha1sum "$f" | cut -c1-10)
  sed -i -E "s#(href|src)=\"$f(\\?v=[0-9a-f]*)?\"#\\1=\"$f?v=$h\"#" index.html
done
