# How-To: Building Custom Tools

Define a tool (a struct or a closure), read its arguments with `ToolArgs`, register it, and test it. Doc 04 is
the reference for the tool runtime.

---

## 1. The `ToolImpl` trait

```rust
#[async_trait]
pub trait ToolImpl: Send + Sync {
    fn definition(&self) -> Tool;   // Tool::SingleCommand(..) or Tool::MultiCommands(..)
    async fn execute(&self, _ctx: foundation_context::Ctx, arguments: ToolArguments)   // the model's JSON object
        -> Result<ToolCallResult, ToolError>;
}
```

The manager passes the execution context to each tool.
Read the effects you need from that context.
Cancellation drops the future. Use `Drop` to clean up resources such as child processes and connections.

## 2. A single-command tool

```rust
use async_trait::async_trait;
use foundation_ai::agentic::{ToolArgs, ToolCallResult, ToolError, ToolImpl};
use foundation_ai::types::{Args, Tool, ToolArguments, ToolDefinition};
use foundation_jsonschema::scheme;

struct WeatherTool { api_key: String }

#[async_trait]
impl ToolImpl for WeatherTool {
    fn definition(&self) -> Tool {
        Tool::SingleCommand(ToolDefinition {
            name: "get_weather".into(),
            category: "read".into(),
            description: "Get the current weather for a city.".into(),
            arguments: Args::new(
                scheme::object()
                    .required("location", scheme::string().min_len(1).description("City name"))
                    .build(),
            ),
            returns: None,
        })
    }

    async fn execute(&self, _ctx: foundation_context::Ctx, arguments: ToolArguments) -> Result<ToolCallResult, ToolError> {
        let location = ToolArgs::new("get_weather", &arguments).str("location")?;
        let report = self.fetch(location).await.map_err(|e| ToolError::Execution {
            tool: "get_weather".into(),
            reason: e.to_string(),
        })?;
        Ok(ToolCallResult::text(report))
    }
}
```

`Args::from_value(json!({...}))` works too if you'd rather write the schema as
JSON. `returns: Some(Args::new(..))` declares a result schema; OpenAI backends
then mark the function `strict`.

### Or a closure: `FnTool`

For a tool with no state of its own, skip the struct:

```rust
use foundation_ai::agentic::{FnTool, ToolArgs, ToolCallResult};

let greet = FnTool::new(
    "greet",
    "Greet someone by name.",
    Args::new(scheme::object().required("name", scheme::string()).build()),
    |_ctx, args: ToolArgs<'_>| {
        // Read what you need first, then move owned values into the future.
        let name = args.str("name").map(str::to_owned);
        async move { Ok(ToolCallResult::text(format!("Hello, {}!", name?))) }
    },
);
let tools = ToolShed::new().tool(greet);   // category defaults to "custom"; .with_category(..)
```

## 3. A multi-command tool

Group related commands under one name; the model picks one with a `command`
argument (`Tool::function_spec` builds a `oneOf` schema for you):

```rust
fn definition(&self) -> Tool {
    Tool::MultiCommands("todo".into(), vec![
        ToolDefinition { name: "add".into(),  category: "todo".into(),
                         description: "Add an item".into(),
                         arguments: Args::new(scheme::object().required("item", scheme::string()).build()),
                         returns: None },
        ToolDefinition { name: "list".into(), category: "todo".into(),
                         description: "List items".into(),
                         arguments: Args::empty(), returns: None },
    ])
}

async fn execute(&self, _ctx: foundation_context::Ctx, arguments: ToolArguments) -> Result<ToolCallResult, ToolError> {
    let args = ToolArgs::new("todo", &arguments);
    match args.str("command")? {
        "add" => self.add(args.str("item")?),
        "list" => self.list(),
        other => Err(ToolError::InvalidArguments {
            tool: "todo".into(),
            reason: format!("unknown command '{other}'"),
        }),
    }
}
```

The built-in `memory` and `agent` tools follow this pattern.

## 4. Reading arguments

Before `execute` runs, the arguments are checked against your schema
(`arguments`, or the chosen command's schema for a multi-command tool). A
violation goes back to the model as an `InvalidArguments` result and your tool
is not called, so a `required` string is guaranteed present by the time you
read it.

The arguments are the JSON object the model sent (`ToolArguments`, a
`serde_json::Map`). Read them with `ToolArgs` — it also accepts the spellings
some models use (a number or boolean as text):

```rust
use foundation_ai::agentic::ToolArgs;

let args = ToolArgs::new("my_tool", &arguments);
let path = args.str("path")?;                              // &str
let limit = args.opt_usize("limit")?.unwrap_or(10);        // integer or "10"; negative is an error
let verbose = args.opt_bool("verbose")?.unwrap_or(false);  // true or "true"
let ratio = args.f64("ratio")?;                            // any number
let tags: Option<serde_json::Value> = args.opt_value("tags"); // arrays, objects, … as JSON

// Or everything at once:
#[derive(Deserialize)]
struct EditArgs { path: String, old_string: String, new_string: String, #[serde(default)] replace_all: bool }
let EditArgs { path, old_string, new_string, replace_all } = args.parse()?;
```

Every getter returns `ToolError::InvalidArguments` naming the tool and the
key; the `opt_*` getters return `Ok(None)` only when the key is absent, and an
error when it is present with the wrong type.

Every backend hands the tool the same thing: the JSON object from the
model's call, with no conversion in between. A call whose arguments are not a
JSON object is logged and reaches validation with no arguments.

## 5. Errors

```rust
pub enum ToolError {
    UnknownTool(String),
    InvalidArguments { tool: String, reason: String },
    Execution { tool: String, reason: String },
    Timeout { tool: String },
    Cancelled(String),
    NotActive(String),   // the model called a tool `shed` hasn't returned yet
}
```

An `Err` is not fatal to the turn: the loop turns it into a
`Messages::ToolResult` (with `error_detail`) and the model sees it. So:

- `InvalidArguments` for bad input — say what was wrong, the model can retry.
- `Execution` for runtime failures — include enough detail to pick another
  approach.
- `Timeout` is the only kind retried by the default `ToolRetryConfig`.

A panic inside `execute` is caught and reported as `Execution`.

## 6. Categories

`category` is a free-form tag used for grouping and by tool discovery
(`shed`). The built-ins use `read`, `write`, `edit`, `shell`, `search`,
`search_files`, `memory`, `agent` and `discovery`. It doesn't change how the
loop runs the tool.

## 7. Registering

Tools go in the session's `ToolShed`:

```rust
let agent = AgentSession::builder(router)
    .with_model("my-model")
    .with_toolshed(ToolShed::new().tool(WeatherTool { api_key }))
    .build().await?;
```

A tool that needs the session (its context, memory or id) is added as a
constructor, which `build()` calls with the session's parts:

```rust
use foundation_ai::agentic::tool_fn;

let tools = ToolShed::new().tool(tool_fn("notes", |s| {
    Arc::new(NotesTool::new(Arc::clone(&s.memory))) as Arc<dyn ToolImpl>
}));
```

The model finds the tool through the `shed` meta-tool — write a `description`
that says what the tool is for, since that is what `shed` searches. Bundles:
`ToolPreset::from_tools(vec![..])`, passed to `ToolShed::tools(..)`.

## 8. Dependencies between calls

A model may send several calls with `depends_on` ids. The manager orders them
(Doc 04 §4) and runs them one after another. A tool doesn't see its
dependencies' results directly; the model reads them on the next round.

## 9. Testing

```rust
#[test]
fn weather_tool_reads_location() {
    let tool = WeatherTool { api_key: "test".into() };

    let Tool::SingleCommand(def) = tool.definition() else { panic!("expected single command") };
    assert_eq!(def.name, "get_weather");

    let args = ToolArguments::from_iter([("location".to_string(), serde_json::json!("London"))]);
    let result = futures_lite::future::block_on(tool.execute(args)).expect("runs");
    assert!(matches!(result.content, UserModelContent::Text(_)));
}
```

For whole-turn tests, `agentic::testing` (feature `testing`) has
`MockModelProvider` (scripted model replies, e.g. `mock_tool_call(..)`) and
`MockTool`.
