fn main() {
    for path in [
        "native/bridge.c",
        "vendor/yyjson/yyjson.c",
        "vendor/yyjson/yyjson.h",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    cc::Build::new()
        .files(["vendor/yyjson/yyjson.c", "native/bridge.c"])
        .include("vendor/yyjson")
        .define("YYJSON_DISABLE_INCR_READER", "1")
        .define("YYJSON_DISABLE_WRITER", "1")
        .define("YYJSON_DISABLE_UTILS", "1")
        .define("YYJSON_DISABLE_NON_STANDARD", "1")
        .define("YYJSON_READER_DEPTH_LIMIT", "128")
        .warnings(false)
        .compile("immutablejson_yyjson");
}
