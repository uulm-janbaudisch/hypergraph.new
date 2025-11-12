fn main() {
    #[cfg(feature = "cxx")]
    cxx_build::bridge("src/cxx.rs").compile("partitioner");
}
