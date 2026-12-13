#![cfg_attr(test, no_main)]

use foundation_wasm::{abi::web, internal_api, Params, ReturnTypeHints};

#[no_mangle]
extern "C" fn main() {
    let console_log = web::register_function(
        r"
        function(message){
            console.log(message);
        }",
    );

    console_log.invoke_no_return(&[Params::Text8("Hello from intro")]);

    std::panic::set_hook(Box::new(move |e| {
        console_log.invoke_no_return(&[Params::Text8(e.to_string().as_str())]);
    }));

    let _ = web::cache_text("alex");

    let console_log_id = web::allocate_function_reference();
    let instructions = internal_api::create_instructions(100, 100);
    instructions
        .register_function(
            console_log_id,
            "
        function(message){
            console.log(message);
        }",
        )
        .expect("should encode correctly");

    instructions
        .invoke(
            console_log_id,
            Some(&[Params::Text8("Hello from intro")]),
            ReturnTypeHints::None,
        )
        .expect("should register call");

    let _ = web::batch_response(instructions.complete().expect("complete instruction"))
        .expect("should finish successfully");
}
