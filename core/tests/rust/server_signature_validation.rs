//! Runs core/tests/fixtures/server/signature_validation.json against the Rust core.

mod fixture;

use serde_json::{json, Value};
use tac_core::server::signature_validation::{
    raw_websocket_url, webhook_url, websocket_host, websocket_url_and_params, RequestParts,
};

fn parts(p: &Value) -> RequestParts<'_> {
    RequestParts {
        forwarded_proto: p["forwarded_proto"].as_str(),
        forwarded_host: p["forwarded_host"].as_str(),
        host: p["host"].as_str(),
        scheme: p["scheme"].as_str().unwrap(),
        netloc: p["netloc"].as_str().unwrap(),
        path: p["path"].as_str().unwrap(),
        query: p["query"].as_str().unwrap(),
    }
}

#[test]
fn fixtures() {
    for case in fixture::load("server/signature_validation.json") {
        let name = &case["name"];
        let actual: Value = match case["fn"].as_str().unwrap() {
            "webhook_url" => json!(webhook_url(&parts(&case["parts"]))),
            "raw_websocket_url" => json!(raw_websocket_url(&parts(&case["parts"]))),
            "websocket_url_and_params" => {
                let (url, params) = websocket_url_and_params(&parts(&case["parts"]));
                json!({"url": url, "params": params})
            }
            "websocket_host" => json!(websocket_host(
                case["forwarded_host"].as_str(),
                case["host"].as_str()
            )),
            other => panic!("unknown fn {other}"),
        };
        assert_eq!(actual, case["expected"], "{}: {name}", case["fn"]);
    }
}
