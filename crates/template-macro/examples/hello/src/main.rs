use ewe_templates_macro::template;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = json!({ "name": "Alex", "country": "Nigeria" });
    let template = template!(tiny, {
        [hello, "Hello, {name} from {country}!"],
    });

    println!("{}", template.render("hello", &data)?);
    Ok(())
}
