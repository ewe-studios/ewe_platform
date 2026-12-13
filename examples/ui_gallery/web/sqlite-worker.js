import initialize from "/sqlite/index.mjs";

const sqlite = initialize().then((api) => {
  if (!api.oo1.OpfsDb) throw new Error("The browser cannot open the private SQLite database.");
  return new api.oo1.OpfsDb("/ewe-gallery.sqlite3", "c");
});

function parameter({ kind, value }) {
  if (kind === "integer") return BigInt(value);
  if (kind === "blob") return Uint8Array.from(value);
  return value ?? null;
}

function column(value) {
  if (value === null) return { kind: "null" };
  if (value instanceof Uint8Array) return { kind: "blob", value: [...value] };
  if (typeof value === "string") return { kind: "text", value };
  if (typeof value === "bigint" || Number.isInteger(value)) {
    return { kind: "integer", value: String(value) };
  }
  return { kind: "real", value };
}

function execute(database, { operation, sql, params, statements }) {
  switch (operation) {
    case "query":
      return database.exec({
        sql,
        bind: params.map(parameter),
        rowMode: "object",
        returnValue: "resultRows",
      }).map((row) => Object.entries(row).map(([name, value]) => [name, column(value)]));
    case "execute":
      database.exec({ sql, bind: params.map(parameter) });
      return database.changes();
    case "batch":
      database.exec(sql);
      return null;
    case "transaction":
      return database.transaction(() => {
        for (const [statement, arguments_] of statements) {
          database.exec({ sql: statement, bind: arguments_.map(parameter) });
        }
        return null;
      });
    default:
      throw new Error("Invalid SQLite gallery operation.");
  }
}

self.addEventListener("message", async ({ data }) => {
  const { id, request } = data;
  try {
    const result = execute(await sqlite, JSON.parse(request));
    self.postMessage({ id, result: JSON.stringify(result) });
  } catch (error) {
    self.postMessage({ id, error: String(error) });
  }
});
