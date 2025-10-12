mod src;

use std::path::PathBuf;
use protobuf_codegen::CodeGen;

fn main() {

    // Get the manifest directory of this crate
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());

    // Construct path to the riak_pb submodule
    let proto_src_dir = manifest_dir.join("riak_pb").join("src");

    let proto_filenames = vec!["riak_kv.proto", "riak.proto"]; // "riak_dt.proto", "riak_ts.proto", "riak_search.proto", "riak_yokozuna.proto"];

    let proto_files: Vec<PathBuf> = proto_filenames.iter()
        .filter_map(|filename| {
            return Some(proto_src_dir.join(filename));
        })
        .collect();

    let output_dir = manifest_dir.join("src").join("proto");

    println!("{:?}", proto_files);


    CodeGen::new()
        .inputs(proto_filenames)
        .include(proto_src_dir)
        .output_dir(output_dir)
        .dependency(protobuf_well_known_types::get_dependency("protobuf_well_known_types"))
        .generate_and_compile()
        .unwrap();
}
