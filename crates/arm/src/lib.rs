//! Interpréteur de processeurs ARM, générique sur un trait `Bus`.
//!
//! Le même cœur servira à la GBA (ARM7TDMI), à la DS (ARM7 + ARM9) puis à la
//! 3DS. Son contenu arrive au jalon 3.

#![forbid(unsafe_code)]
