# Day 4: Perilous Pier

## Part 1

Used brute force recursive solution. Knew it would not work for part 2.
Plow through all the `?`s replacing with all possible instructions, then
find the shortest repeating string for each variation (leaf on the tree).

E.g. Generate all possible barcodes.

## Part 2

Break codes into [1, 2, 3, 4, ...] length chunks. Check if the chunks are
compatible with each other, that is do their letters match and/or is there
a don't care. As we are counting up in chunk size, once we find a valid
chunk size we have also found the smallest repeating pattern.

The last chunk may be smaller than earlier ones, so only check the characters
in the chunk against the 'master' where we track valid characters.