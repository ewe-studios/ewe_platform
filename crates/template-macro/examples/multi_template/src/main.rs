use ewe_templates_macro::template;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = json!({ "name": "Alex", "country": "Nigeria" });
    let templates = template!(jinja, {
        [index, "Hello, {{ name }}!"],
        [about, "{{ name }} is from {{ country }}."],
    });

    for page in ["index", "about"] {
        println!("{}", templates.get_template(page)?.render(&data)?);
    }
    Ok(())
}
