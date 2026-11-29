#![cfg(target_family = "wasm")]

use foundation_wasm::{abi::web::register_function, Params};
use foundation_wasm_ui::wasm::dom::DomInvoke;

#[no_mangle]
pub extern "C" fn main() -> u64 {
    let create_node = register_function(
        r"
        function(tag) {
            this.mock.createDom(tag);
            return this.asFakeNode(tag);
        }",
    );

    create_node
        .invoke_for_dom(&[Params::Text8("div")])
        .into_inner()
}
