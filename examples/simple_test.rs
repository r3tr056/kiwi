use kiwi::runtime::{Context, Engine};
use kiwi::value::Value;

fn main() {
    let mut engine = Engine::new();
    
    // Simple variable substitution
    engine.add_template(
        "hello".to_string(),
        "Hello, {{ name }}!"
    ).unwrap();
    
    let mut context = Context::new();
    context.set("name".to_string(), Value::String("World".to_string()));
    
    let result = engine.render("hello", &mut context).unwrap();
    println!("Simple: {}", result);
    assert_eq!(result, "Hello, World!");
    
    // With filter
    engine.add_template(
        "filter".to_string(),
        "Hello, {{ name | upper }}!"
    ).unwrap();
    
    let result = engine.render("filter", &mut context).unwrap();
    println!("Filter: {}", result);
    assert_eq!(result, "Hello, WORLD!");
    
    // With loop
    engine.add_template(
        "loop".to_string(),
        "{% for item in items %}{{ item }}, {% endfor %}done"
    ).unwrap();
    
    context.set("items".to_string(), Value::List(vec![
        Value::String("apple".to_string()),
        Value::String("banana".to_string()),
        Value::String("cherry".to_string()),
    ]));
    
    let result = engine.render("loop", &mut context).unwrap();
    println!("Loop: {}", result);
    assert_eq!(result, "apple, banana, cherry, done");
    
    // With if/else
    engine.add_template(
        "conditional".to_string(),
        "{% if score >= 90 %}A{% elif score >= 80 %}B{% else %}C{% endif %}"
    ).unwrap();
    
    context.set("score".to_string(), Value::Int(95));
    let result = engine.render("conditional", &mut context).unwrap();
    println!("Conditional: {}", result);
    assert_eq!(result, "A");
    
    println!("\nAll tests passed! ✅");
}
