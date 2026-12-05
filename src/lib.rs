// What do we need?
// 1. building a kd-tree
// 2. storing it on disk (compressed)
// 3. querying it from dist (decompress)
// 4. integrate with datafusion (static mode, no live inserts)
// 5. custom typesystem
//    - temporal types
//    - spatial types
//    - ranges
//    - multiranges
//    - string/binary types
//    - changes -> temporal types
//    - multi-changes
//    - something else?
// 6. custom operations
