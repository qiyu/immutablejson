use limits::MAX_DEPTH;
#[path = "src/limits.rs"]
mod limits;

fn main() {
    for path in [
        "native/bridge.c",
        "src/limits.rs",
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
        // yyjson rejects a container when its depth reaches this limit.
        .define(
            "YYJSON_READER_DEPTH_LIMIT",
            (MAX_DEPTH + 1).to_string().as_str(),
        )
        .warnings(false)
        .compile("immutablejson_yyjson");
}
