fn main() {
    let schema = tess_protocol::schema::schema();
    println!(
        "{}",
        serde_json::to_string_pretty(&schema).expect("the schema is JSON")
    );
}
