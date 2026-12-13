// Keep Turso handles in the browser realm that opens the database.
export async function connectTurso(name, moduleUrl) {
  const url = new URL(moduleUrl, location.href);
  if (url.origin !== location.origin) {
    throw new Error("Serve the Turso module from the application origin.");
  }
  if (!navigator.storage?.getDirectory) {
    throw new Error("The browser cannot open its private file system.");
  }
  const { connect } = await import(url.href);
  const database = await connect(name);
  if (database.memory) {
    await database.close();
    throw new Error("Turso did not open a persistent database.");
  }
  return new TursoConnection(database);
}

class TursoConnection {
  #database;

  constructor(database) {
    this.#database = database;
  }

  openCursor(sql, params) {
    return new TursoCursor(this.#rows(sql, params));
  }

  async *#rows(sql, params) {
    const statement = this.#database.prepare(sql);
    try {
      statement.raw(true).safeIntegers(true);
      const columns = statement.columns();
      for await (const row of statement.iterate(params)) {
        yield columns.map((column, index) => [column.name, row[index]]);
      }
    } finally {
      await statement.close();
    }
  }

  async execute(sql, params) {
    const { changes } = await this.#database.run(sql, params);
    return BigInt(changes);
  }

  async executeBatch(sql) {
    await this.#database.exec(sql);
  }

  async transaction(statements) {
    await this.#database.batch(
      statements.map(([sql, args]) => ({ sql, args })),
      "immediate",
    );
  }

  async close() {
    await this.#database.close();
  }
}

class TursoCursor {
  #iterator;

  constructor(iterator) {
    this.#iterator = iterator;
  }

  async nextRow() {
    const { done, value } = await this.#iterator.next();
    return done ? null : value;
  }

  async cancel() {
    await this.#iterator.return();
  }
}
