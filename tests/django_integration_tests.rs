use kiwi::runtime::{Context, Engine};
use kiwi::value::Value;
use std::collections::HashMap;

#[test]
fn test_template_variable_resolution() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ user.name }} - {{ user.email }}")
        .unwrap();

    let mut context = Context::new();
    let mut user = HashMap::new();
    user.insert("name".to_string(), Value::String("John Doe".to_string()));
    user.insert("email".to_string(), Value::String("john@example.com".to_string()));
    context.set("user".to_string(), Value::Object(user));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "John Doe - john@example.com");
}

#[test]
fn test_list_display_with_loop() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "<ul>{% for item in items %}<li>{{ item }}</li>{% endfor %}</ul>",
        )
        .unwrap();

    let mut context = Context::new();
    context.set(
        "items".to_string(),
        Value::List(vec![
            Value::String("Apple".to_string()),
            Value::String("Banana".to_string()),
            Value::String("Cherry".to_string()),
        ]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "<ul><li>Apple</li><li>Banana</li><li>Cherry</li></ul>");
}

#[test]
fn test_conditional_rendering() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% if user.is_authenticated %}Welcome, {{ user.name }}!{% else %}Please log in.{% endif %}",
        )
        .unwrap();

    let mut context = Context::new();
    
    // Authenticated user
    let mut user = HashMap::new();
    user.insert("is_authenticated".to_string(), Value::Bool(true));
    user.insert("name".to_string(), Value::String("Alice".to_string()));
    context.set("user".to_string(), Value::Object(user.clone()));
    
    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "Welcome, Alice!");

    // Anonymous user
    user.insert("is_authenticated".to_string(), Value::Bool(false));
    context.set("user".to_string(), Value::Object(user));
    
    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "Please log in.");
}

#[test]
fn test_filter_chaining() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ text | lower | title }}")
        .unwrap();

    let mut context = Context::new();
    context.set("text".to_string(), Value::String("HELLO WORLD".to_string()));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "Hello World");
}

#[test]
fn test_default_filter_with_missing_variable() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ missing_var | default('N/A') }}")
        .unwrap();

    let mut context = Context::new();
    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "N/A");
}

#[test]
fn test_length_filter() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ items | length }} items")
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
    assert_eq!(result, "3 items");
}

#[test]
fn test_join_filter() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ tags | join(', ') }}")
        .unwrap();

    let mut context = Context::new();
    context.set(
        "tags".to_string(),
        Value::List(vec![
            Value::String("python".to_string()),
            Value::String("django".to_string()),
            Value::String("rust".to_string()),
        ]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "python, django, rust");
}

#[test]
fn test_loop_special_variables() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% for item in items %}{{ loop.index }}: {{ item }}{% if not loop.last %}, {% endif %}{% endfor %}",
        )
        .unwrap();

    let mut context = Context::new();
    context.set(
        "items".to_string(),
        Value::List(vec![
            Value::String("A".to_string()),
            Value::String("B".to_string()),
            Value::String("C".to_string()),
        ]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "1: A, 2: B, 3: C");
}

#[test]
fn test_nested_loops() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% for row in matrix %}{% for cell in row %}{{ cell }} {% endfor %}| {% endfor %}",
        )
        .unwrap();

    let mut context = Context::new();
    context.set(
        "matrix".to_string(),
        Value::List(vec![
            Value::List(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            Value::List(vec![Value::Int(4), Value::Int(5), Value::Int(6)]),
        ]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "1 2 3 | 4 5 6 | ");
}

#[test]
fn test_dict_iteration() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% for key, value in data %}{{ key }}: {{ value }}; {% endfor %}",
        )
        .unwrap();

    let mut context = Context::new();
    let mut data = HashMap::new();
    data.insert("name".to_string(), Value::String("Alice".to_string()));
    data.insert("age".to_string(), Value::Int(30));
    context.set("data".to_string(), Value::Object(data));

    let result = engine.render("test", &mut context).unwrap();
    // Note: HashMap iteration order is not guaranteed, so we check both possible orders
    assert!(
        result == "name: Alice; age: 30; " || result == "age: 30; name: Alice; "
    );
}

#[test]
fn test_comparison_operators() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% if score >= 90 %}A{% elif score >= 80 %}B{% elif score >= 70 %}C{% else %}F{% endif %}",
        )
        .unwrap();

    let mut context = Context::new();
    
    context.set("score".to_string(), Value::Int(95));
    assert_eq!(engine.render("test", &mut context).unwrap(), "A");
    
    context.set("score".to_string(), Value::Int(85));
    assert_eq!(engine.render("test", &mut context).unwrap(), "B");
    
    context.set("score".to_string(), Value::Int(75));
    assert_eq!(engine.render("test", &mut context).unwrap(), "C");
    
    context.set("score".to_string(), Value::Int(50));
    assert_eq!(engine.render("test", &mut context).unwrap(), "F");
}

#[test]
fn test_string_concatenation() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ first_name ~ ' ' ~ last_name }}")
        .unwrap();

    let mut context = Context::new();
    context.set("first_name".to_string(), Value::String("John".to_string()));
    context.set("last_name".to_string(), Value::String("Doe".to_string()));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "John Doe");
}

#[test]
fn test_arithmetic_operations() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ (price * quantity) + tax }}")
        .unwrap();

    let mut context = Context::new();
    context.set("price".to_string(), Value::Float(10.5));
    context.set("quantity".to_string(), Value::Int(3));
    context.set("tax".to_string(), Value::Float(2.5));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "34");
}

#[test]
fn test_in_operator() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% if 'admin' in user.roles %}Admin{% else %}User{% endif %}",
        )
        .unwrap();

    let mut context = Context::new();
    let mut user = HashMap::new();
    user.insert(
        "roles".to_string(),
        Value::List(vec![
            Value::String("admin".to_string()),
            Value::String("moderator".to_string()),
        ]),
    );
    context.set("user".to_string(), Value::Object(user));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "Admin");
}

#[test]
fn test_is_tests() {
    let mut engine = Engine::new();
    
    // Test 'even' test
    engine
        .add_template("even".to_string(), "{% if num is even %}Even{% else %}Odd{% endif %}")
        .unwrap();
    
    let mut context = Context::new();
    context.set("num".to_string(), Value::Int(4));
    assert_eq!(engine.render("even", &mut context).unwrap(), "Even");
    
    context.set("num".to_string(), Value::Int(5));
    assert_eq!(engine.render("even", &mut context).unwrap(), "Odd");
    
    // Test 'divisibleby' test
    engine
        .add_template("div".to_string(), "{% if num is divisibleby(3) %}Yes{% else %}No{% endif %}")
        .unwrap();
    
    context.set("num".to_string(), Value::Int(9));
    assert_eq!(engine.render("div", &mut context).unwrap(), "Yes");
    
    context.set("num".to_string(), Value::Int(10));
    assert_eq!(engine.render("div", &mut context).unwrap(), "No");
}

#[test]
fn test_empty_list_handling() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% for item in items %}{{ item }}{% else %}No items{% endfor %}",
        )
        .unwrap();

    let mut context = Context::new();
    context.set("items".to_string(), Value::List(vec![]));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "No items");
}

#[test]
fn test_with_statement_scope() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% with total = items | length %}Total: {{ total }}{% endwith %}",
        )
        .unwrap();

    let mut context = Context::new();
    context.set(
        "items".to_string(),
        Value::List(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "Total: 3");
}

#[test]
fn test_complex_template() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            r#"<div class="user-profile">
  <h1>{{ user.name | title }}</h1>
  <p>Email: {{ user.email | default('Not provided') }}</p>
  {% if user.posts %}
    <h2>Posts ({{ user.posts | length }})</h2>
    <ul>
    {% for post in user.posts %}
      <li>
        <strong>{{ post.title }}</strong>
        <span>{{ post.views }} views</span>
        {% if post.published %}
          <span class="published">Published</span>
        {% endif %}
      </li>
    {% endfor %}
    </ul>
  {% else %}
    <p>No posts yet.</p>
  {% endif %}
</div>"#,
        )
        .unwrap();

    let mut context = Context::new();
    
    let mut user = HashMap::new();
    user.insert("name".to_string(), Value::String("jane doe".to_string()));
    user.insert("email".to_string(), Value::String("jane@example.com".to_string()));
    
    let mut post1 = HashMap::new();
    post1.insert("title".to_string(), Value::String("First Post".to_string()));
    post1.insert("views".to_string(), Value::Int(150));
    post1.insert("published".to_string(), Value::Bool(true));
    
    let mut post2 = HashMap::new();
    post2.insert("title".to_string(), Value::String("Second Post".to_string()));
    post2.insert("views".to_string(), Value::Int(75));
    post2.insert("published".to_string(), Value::Bool(false));
    
    user.insert(
        "posts".to_string(),
        Value::List(vec![
            Value::Object(post1),
            Value::Object(post2),
        ]),
    );
    
    context.set("user".to_string(), Value::Object(user));

    let result = engine.render("test", &mut context).unwrap();
    assert!(result.contains("Jane Doe"));
    assert!(result.contains("jane@example.com"));
    assert!(result.contains("Posts (2)"));
    assert!(result.contains("First Post"));
    assert!(result.contains("150 views"));
    assert!(result.contains("class=\"published\""));
    assert!(result.contains("Second Post"));
    assert!(result.contains("75 views"));
}

#[test]
fn test_url_building() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "<a href=\"/user/{{ user.id }}/posts\">View Posts</a>",
        )
        .unwrap();

    let mut context = Context::new();
    let mut user = HashMap::new();
    user.insert("id".to_string(), Value::Int(42));
    context.set("user".to_string(), Value::Object(user));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "<a href=\"/user/42/posts\">View Posts</a>");
}

#[test]
fn test_form_rendering() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            r#"<form method="post">
  {% for field in form.fields %}
  <div class="field">
    <label>{{ field.label }}</label>
    <input type="{{ field.type }}" name="{{ field.name }}" value="{{ field.value | default('') }}">
    {% if field.error %}
    <span class="error">{{ field.error }}</span>
    {% endif %}
  </div>
  {% endfor %}
  <button type="submit">Submit</button>
</form>"#,
        )
        .unwrap();

    let mut context = Context::new();
    
    let mut field1 = HashMap::new();
    field1.insert("label".to_string(), Value::String("Username".to_string()));
    field1.insert("type".to_string(), Value::String("text".to_string()));
    field1.insert("name".to_string(), Value::String("username".to_string()));
    field1.insert("value".to_string(), Value::String("john".to_string()));
    
    let mut field2 = HashMap::new();
    field2.insert("label".to_string(), Value::String("Email".to_string()));
    field2.insert("type".to_string(), Value::String("email".to_string()));
    field2.insert("name".to_string(), Value::String("email".to_string()));
    field2.insert("error".to_string(), Value::String("Invalid email".to_string()));
    
    let mut form = HashMap::new();
    form.insert(
        "fields".to_string(),
        Value::List(vec![
            Value::Object(field1),
            Value::Object(field2),
        ]),
    );
    
    context.set("form".to_string(), Value::Object(form));

    let result = engine.render("test", &mut context).unwrap();
    assert!(result.contains("Username"));
    assert!(result.contains("value=\"john\""));
    assert!(result.contains("Email"));
    assert!(result.contains("Invalid email"));
}

#[test]
fn test_pagination() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            r#"<div class="pagination">
  {% if page.has_previous %}
    <a href="?page={{ page.previous_page_number }}">Previous</a>
  {% endif %}
  <span>Page {{ page.number }} of {{ page.num_pages }}</span>
  {% if page.has_next %}
    <a href="?page={{ page.next_page_number }}">Next</a>
  {% endif %}
</div>"#,
        )
        .unwrap();

    let mut context = Context::new();
    let mut page = HashMap::new();
    page.insert("has_previous".to_string(), Value::Bool(true));
    page.insert("previous_page_number".to_string(), Value::Int(1));
    page.insert("number".to_string(), Value::Int(2));
    page.insert("num_pages".to_string(), Value::Int(5));
    page.insert("has_next".to_string(), Value::Bool(true));
    page.insert("next_page_number".to_string(), Value::Int(3));
    context.set("page".to_string(), Value::Object(page));

    let result = engine.render("test", &mut context).unwrap();
    assert!(result.contains("?page=1"));
    assert!(result.contains("Page 2 of 5"));
    assert!(result.contains("?page=3"));
}

#[test]
fn test_filters_on_loop_variables() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% for name in names %}{{ name | upper }}{% if not loop.last %}, {% endif %}{% endfor %}",
        )
        .unwrap();

    let mut context = Context::new();
    context.set(
        "names".to_string(),
        Value::List(vec![
            Value::String("alice".to_string()),
            Value::String("bob".to_string()),
            Value::String("charlie".to_string()),
        ]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "ALICE, BOB, CHARLIE");
}

#[test]
fn test_nested_object_access() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ company.address.city }}, {{ company.address.country }}")
        .unwrap();

    let mut context = Context::new();
    let mut address = HashMap::new();
    address.insert("city".to_string(), Value::String("New York".to_string()));
    address.insert("country".to_string(), Value::String("USA".to_string()));
    
    let mut company = HashMap::new();
    company.insert("address".to_string(), Value::Object(address));
    
    context.set("company".to_string(), Value::Object(company));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "New York, USA");
}

#[test]
fn test_list_slicing() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{% for item in items[:3] %}{{ item }} {% endfor %}")
        .unwrap();

    let mut context = Context::new();
    context.set(
        "items".to_string(),
        Value::List(vec![
            Value::Int(1),
            Value::Int(2),
            Value::Int(3),
            Value::Int(4),
            Value::Int(5),
        ]),
    );

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "1 2 3 ");
}

#[test]
fn test_boolean_logic() {
    let mut engine = Engine::new();
    engine
        .add_template(
            "test".to_string(),
            "{% if is_admin and is_active %}Full Access{% elif is_admin or is_moderator %}Limited Access{% else %}Read Only{% endif %}",
        )
        .unwrap();

    let mut context = Context::new();
    
    context.set("is_admin".to_string(), Value::Bool(true));
    context.set("is_active".to_string(), Value::Bool(true));
    context.set("is_moderator".to_string(), Value::Bool(false));
    assert_eq!(engine.render("test", &mut context).unwrap(), "Full Access");
    
    context.set("is_admin".to_string(), Value::Bool(true));
    context.set("is_active".to_string(), Value::Bool(false));
    assert_eq!(engine.render("test", &mut context).unwrap(), "Limited Access");
    
    context.set("is_admin".to_string(), Value::Bool(false));
    context.set("is_moderator".to_string(), Value::Bool(true));
    assert_eq!(engine.render("test", &mut context).unwrap(), "Limited Access");
    
    context.set("is_admin".to_string(), Value::Bool(false));
    context.set("is_moderator".to_string(), Value::Bool(false));
    assert_eq!(engine.render("test", &mut context).unwrap(), "Read Only");
}

#[test]
fn test_safe_navigation() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ user.profile.bio | default('No bio') }}")
        .unwrap();

    let mut context = Context::new();
    let user = HashMap::new();
    context.set("user".to_string(), Value::Object(user));

    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "No bio");
}

#[test]
fn test_number_formatting_filters() {
    let mut engine = Engine::new();
    
    // Test abs filter
    engine.add_template("abs".to_string(), "{{ num | abs }}").unwrap();
    let mut context = Context::new();
    context.set("num".to_string(), Value::Int(-42));
    assert_eq!(engine.render("abs", &mut context).unwrap(), "42");
    
    // Test round filter
    engine.add_template("round".to_string(), "{{ num | round }}").unwrap();
    context.set("num".to_string(), Value::Float(3.7));
    assert_eq!(engine.render("round", &mut context).unwrap(), "4");
}

#[test]
fn test_string_filters() {
    let mut engine = Engine::new();
    
    // Test trim
    engine.add_template("trim".to_string(), "{{ text | trim }}").unwrap();
    let mut context = Context::new();
    context.set("text".to_string(), Value::String("  hello  ".to_string()));
    assert_eq!(engine.render("trim", &mut context).unwrap(), "hello");
    
    // Test capitalize
    engine.add_template("cap".to_string(), "{{ text | capitalize }}").unwrap();
    context.set("text".to_string(), Value::String("hello world".to_string()));
    assert_eq!(engine.render("cap", &mut context).unwrap(), "Hello world");
    
    // Test replace
    engine.add_template("replace".to_string(), "{{ text | replace('world', 'universe') }}").unwrap();
    context.set("text".to_string(), Value::String("hello world".to_string()));
    assert_eq!(engine.render("replace", &mut context).unwrap(), "hello universe");
}

#[test]
fn test_list_filters() {
    let mut engine = Engine::new();
    
    // Test first
    engine.add_template("first".to_string(), "{{ items | first }}").unwrap();
    let mut context = Context::new();
    context.set(
        "items".to_string(),
        Value::List(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
    );
    assert_eq!(engine.render("first", &mut context).unwrap(), "1");
    
    // Test last
    engine.add_template("last".to_string(), "{{ items | last }}").unwrap();
    assert_eq!(engine.render("last", &mut context).unwrap(), "3");
    
    // Test reverse
    engine.add_template("reverse".to_string(), "{% for item in items | reverse %}{{ item }}{% endfor %}").unwrap();
    assert_eq!(engine.render("reverse", &mut context).unwrap(), "321");
}

#[test]
fn test_not_operator() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{% if not is_disabled %}Enabled{% else %}Disabled{% endif %}")
        .unwrap();

    let mut context = Context::new();
    context.set("is_disabled".to_string(), Value::Bool(false));
    assert_eq!(engine.render("test", &mut context).unwrap(), "Enabled");
    
    context.set("is_disabled".to_string(), Value::Bool(true));
    assert_eq!(engine.render("test", &mut context).unwrap(), "Disabled");
}

#[test]
fn test_raw_block() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{% raw %}{{ this is not parsed }}{% endraw %}")
        .unwrap();

    let mut context = Context::new();
    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "{{ this is not parsed }}");
}

#[test]
fn test_comments() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "Hello{# this is a comment #} World")
        .unwrap();

    let mut context = Context::new();
    let result = engine.render("test", &mut context).unwrap();
    assert_eq!(result, "Hello World");
}

#[test]
fn test_multiple_filters_with_args() {
    let mut engine = Engine::new();
    engine
        .add_template("test".to_string(), "{{ text | truncate(10) | upper }}")
        .unwrap();

    let mut context = Context::new();
    context.set("text".to_string(), Value::String("hello beautiful world".to_string()));

    let result = engine.render("test", &mut context).unwrap();
    assert!(result.starts_with("HELLO"));
}
