#!/bin/sh
# Script to generate stubs.h from stub.com

INPUT="$1"
OUTPUT="$2"

SIZE=$(stat -f %z "$INPUT" 2>/dev/null || stat -c %s "$INPUT" 2>/dev/null)

echo "/* Generated file, do not commit */" > "$OUTPUT"
echo "" >> "$OUTPUT"
echo "static unsigned char stub_data[] = {" >> "$OUTPUT"
xxd -i - < "$INPUT" | sed -e "s/^/  /" >> "$OUTPUT"
echo "};" >> "$OUTPUT"
echo "" >> "$OUTPUT"
echo "const zpack_stub ZPACK_STUBS[] = {" >> "$OUTPUT"
echo "  {" >> "$OUTPUT"
echo "    \"stub\"," >> "$OUTPUT"
echo "    $SIZE," >> "$OUTPUT"
echo "    stub_data" >> "$OUTPUT"
echo "  }" >> "$OUTPUT"
echo "};" >> "$OUTPUT"
