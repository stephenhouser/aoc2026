# Day 1:  Dusty Shed

## Part 1

Container ID numbers; contraptions, gizmos, apparatus; find three most common numbers in list.
Multiply the numbers together to get answer.

Run through list and dump into a hash map of part id -> count of that part.
Convert to vector of (part, count). Sort the first `n` elements (select_nth).
Multiply out the product of those three.

## Part 2

Same, but find smallest numbers.