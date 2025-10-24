
    use kiwi::runtime::{Context, Engine};
    use kiwi::value::Value;
    use std::collections::HashMap;
    
    #[test]
    fn test_simple_variable() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "Hello, {{ name }}!")
            .unwrap();
    
        let mut context = Context::new();
        context.set("name".to_string(), Value::String("World".to_string()));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "Hello, World!");
    }
    
    #[test]
    fn test_if_statement() {
        let mut engine = Engine::new();
        engine
            .add_template(
                "test".to_string(),
                "{% if show %}Visible{% else %}Hidden{% endif %}",
            )
            .unwrap();
    
        let mut context = Context::new();
        context.set("show".to_string(), Value::Bool(true));
        assert_eq!(engine.render("test", &mut context).unwrap(), "Visible");
    
        context.set("show".to_string(), Value::Bool(false));
        assert_eq!(engine.render("test", &mut context).unwrap(), "Hidden");
    }
    
    #[test]
    fn test_for_loop() {
        let mut engine = Engine::new();
        engine
            .add_template(
                "test".to_string(),
                "{% for item in items %}{{ item }},{% endfor %}",
            )
            .unwrap();
    
        let mut context = Context::new();
        context.set(
            "items".to_string(),
            Value::List(vec![
                Value::String("a".to_string()),
                Value::String("b".to_string()),
                Value::String("c".to_string()),
            ]),
        );
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "a,b,c,");
    }
    
    #[test]
    fn test_filter_upper() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ text | upper }}")
            .unwrap();
    
        let mut context = Context::new();
        context.set("text".to_string(), Value::String("hello".to_string()));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "HELLO");
    }
    
    #[test]
    fn test_filter_default() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ value | default('N/A') }}")
            .unwrap();
    
        let mut context = Context::new();
        context.set("value".to_string(), Value::Null);
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "N/A");
    }
    
    #[test]
    fn test_filter_length() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ items | length }}")
            .unwrap();
    
        let mut context = Context::new();
        context.set(
            "items".to_string(),
            Value::List(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
            ]),
        );
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "3");
    }
    
    #[test]
    fn test_test_defined() {
        let mut engine = Engine::new();
        engine
            .add_template(
                "test".to_string(),
                "{% if var is defined %}yes{% else %}no{% endif %}",
            )
            .unwrap();
    
        let mut context = Context::new();
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "no");
    
        context.set("var".to_string(), Value::Int(42));
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "yes");
    }
    
    #[test]
    fn test_loop_context() {
        let mut engine = Engine::new();
        engine
            .add_template(
                "test".to_string(),
                "{% for i in items %}{{ loop.index }}.{{ i }} {% endfor %}",
            )
            .unwrap();
    
        let mut context = Context::new();
        context.set(
            "items".to_string(),
            Value::List(vec![
                Value::String("a".to_string()),
                Value::String("b".to_string()),
            ]),
        );
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "1.a 2.b ");
    }
    
    #[test]
    fn test_dict_access() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ user.name }} is {{ user.age }}")
            .unwrap();
    
        let mut user_map = HashMap::new();
        user_map.insert("name".to_string(), Value::String("Alice".to_string()));
        user_map.insert("age".to_string(), Value::Int(30));
    
        let mut context = Context::new();
        context.set("user".to_string(), Value::Object(user_map));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "Alice is 30");
    }
    
    #[test]
    fn test_arithmetic() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ a + b }} {{ a * b }}")
            .unwrap();
    
        let mut context = Context::new();
        context.set("a".to_string(), Value::Int(5));
        context.set("b".to_string(), Value::Int(3));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "8 15");
    }
    
    #[test]
    fn test_comparison() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{% if x > y %}yes{% else %}no{% endif %}")
            .unwrap();
    
        let mut context = Context::new();
        context.set("x".to_string(), Value::Int(10));
        context.set("y".to_string(), Value::Int(5));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "yes");
    }
    
    #[test]
    fn test_string_concatenation() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ first ~ ' ' ~ last }}")
            .unwrap();
    
        let mut context = Context::new();
        context.set("first".to_string(), Value::String("John".to_string()));
        context.set("last".to_string(), Value::String("Doe".to_string()));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "John Doe");
    }
    
    #[test]
    fn test_with_statement() {
        let mut engine = Engine::new();
        engine
            .add_template(
                "test".to_string(),
                "{% with greeting='Hello' %}{{ greeting }}, {{ name }}!{% endwith %}",
            )
            .unwrap();
    
        let mut context = Context::new();
        context.set("name".to_string(), Value::String("World".to_string()));
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "Hello, World!");
    }
    
    #[test]
    fn test_set_statement() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{% set x = 42 %}{{ x }}")
            .unwrap();
    
        let mut context = Context::new();
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "42");
    }
    
    #[test]
    fn test_raw_block() {
        let mut engine = Engine::new();
        engine
            .add_template(
                "test".to_string(),
                "{% raw %}{{ this is not parsed }}{% endraw %}",
            )
            .unwrap();
    
        let mut context = Context::new();
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "{{ this is not parsed }}");
    }
    
    #[test]
    fn test_list_slicing() {
        let mut engine = Engine::new();
        engine
            .add_template("test".to_string(), "{{ items[1:3] | join(',') }}")
            .unwrap();
    
        let mut context = Context::new();
        context.set(
            "items".to_string(),
            Value::List(vec![
                Value::Int(0),
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
                Value::Int(4),
            ]),
        );
    
        let result = engine.render("test", &mut context).unwrap();
        assert_eq!(result, "1,2");
    }
