use protobuf::proto;

mod protos {
    include!("proto/generated.rs");
}

use protos::RpbPair;
use protos::RpbGetReq;

fn main() {
    let foo = proto!(RpbPair { key: "foo".as_bytes(), value: "bar".as_bytes()});
    dbg!(foo);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // allow_core_test
    fn set_strings() {
        let foo = proto!(RpbGetReq { bucket: "mybucket".as_bytes(), key: "mykey".as_bytes(), r: 3, basic_quorum: true });


        let bucket = str::from_utf8(foo.bucket());
        let key = str::from_utf8(foo.key());
        assert_eq!(bucket.unwrap(), "mybucket");
        assert_eq!(key.unwrap(), "mykey");
        assert_eq!(foo.r(), 3);

    }
}
