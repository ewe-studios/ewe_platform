// Keep Turso handles inside the browser realm that opens the file.
export async function connectTurso(name, moduleUrl, lockTimeoutMs, cursorIdleMs) {
  const url = new URL(moduleUrl, location.href);
  if (url.origin !== location.origin) {
    throw new Error("Serve the Turso module from the application origin.");
  }
  if (!navigator.storage?.getDirectory || !navigator.locks) {
    throw new Error("The browser cannot coordinate access to its private file system.");
  }
  const { connect } = await import(url.href);
  const connection = new TursoConnection(name, connect, lockTimeoutMs, cursorIdleMs);
  await connection.verify();
  return connection;
}

class TursoConnection {
  #name;
  #connect;
  #lockTimeoutMs;
  #cursorIdleMs;
  #closed = false;
  #operations = new Set();

  constructor(name, connect, lockTimeoutMs, cursorIdleMs) {
    this.#name = name;
    this.#connect = connect;
    this.#lockTimeoutMs = lockTimeoutMs;
    this.#cursorIdleMs = cursorIdleMs;
  }

  async verify() {
    await this.#withDatabase(() => {});
  }

  async #acquire(cancel) {
    if (this.#closed) {
      throw new Error("The browser Turso database is closed.");
    }

    const ready = Promise.withResolvers();
    const release = Promise.withResolvers();
    const deadline = AbortSignal.timeout(this.#lockTimeoutMs);
    const signal = cancel ? AbortSignal.any([deadline, cancel]) : deadline;
    const lock = navigator.locks.request(
      `foundation-db:turso:${this.#name}`,
      { mode: "exclusive", signal },
      async () => {
        if (this.#closed) {
          throw new Error("The browser Turso database is closed.");
        }
        const database = await this.#connect(this.#name);
        try {
          if (database.memory) {
            throw new Error("Turso did not open a persistent database.");
          }
          ready.resolve(database);
          // The lock covers both the query and the release of the OPFS handles.
          await release.promise;
        } finally {
          await database.close();
        }
      },
    );
    this.#operations.add(lock);
    void lock.then(
      () => this.#operations.delete(lock),
      (error) => {
        this.#operations.delete(lock);
        if (deadline.aborted && !cancel?.aborted && error === deadline.reason) {
          ready.reject(new Error("Timed out waiting for the browser Turso database."));
        } else {
          ready.reject(error);
        }
      },
    );
    const database = await ready.promise;
    return {
      database,
      close() {
        release.resolve();
        return lock;
      },
    };
  }

  async #withDatabase(use) {
    const { database, close } = await this.#acquire();
    let failure;
    try {
      return await use(database);
    } catch (error) {
      failure = error;
      throw error;
    } finally {
      await finish(close, failure);
    }
  }

  openCursor(sql, params) {
    const cancel = new AbortController();
    return new TursoCursor(
      this.#rows(sql, params, cancel.signal),
      cancel,
      this.#cursorIdleMs,
    );
  }

  async *#rows(sql, params, cancel) {
    const { database, close } = await this.#acquire(cancel);
    let statement;
    let failure;
    try {
      cancel.throwIfAborted();
      statement = database.prepare(sql);
      statement.raw(true).safeIntegers(true);
      const columns = statement.columns();
      for await (const row of statement.iterate(params)) {
        yield columns.map((column, index) => [column.name, row[index]]);
      }
    } catch (error) {
      failure = error;
      throw error;
    } finally {
      try {
        await finish(() => statement?.close(), failure);
      } catch (error) {
        failure = error;
        throw error;
      } finally {
        await finish(close, failure);
      }
    }
  }

  async execute(sql, params) {
    return this.#withDatabase(async (database) => {
      const { changes } = await database.run(sql, params);
      return BigInt(changes);
    });
  }

  async executeBatch(sql) {
    await this.#withDatabase((database) => database.exec(sql));
  }

  async transaction(statements) {
    await this.#withDatabase((database) => database.batch(
      statements.map(([sql, args]) => ({ sql, args })),
      "immediate",
    ));
  }

  async close() {
    this.#closed = true;
    await Promise.all(this.#operations);
  }
}

async function finish(cleanup, failure) {
  try {
    await cleanup();
  } catch (error) {
    if (failure) {
      throw new AggregateError([failure, error], `${failure.message}; cleanup failed: ${error.message}`);
    }
    throw error;
  }
}

class TursoCursor {
  #iterator;
  #cancel;
  #idleMs;
  #timer;
  #closing;
  #expired = false;

  constructor(iterator, cancel, idleMs) {
    this.#iterator = iterator;
    this.#cancel = cancel;
    this.#idleMs = idleMs;
  }

  async nextRow() {
    clearTimeout(this.#timer);
    if (this.#expired) {
      await this.#closing;
      throw new Error("The browser Turso row stream expired while idle.");
    }
    const { done, value } = await this.#iterator.next();
    if (!done && !this.#closing) {
      this.#timer = setTimeout(() => {
        this.#expired = true;
        // A late read or cancel will observe a cleanup failure.
        void this.cancel().catch(() => {});
      }, this.#idleMs);
    }
    return done ? null : value;
  }

  async cancel() {
    clearTimeout(this.#timer);
    this.#cancel.abort();
    this.#closing ??= this.#iterator.return();
    await this.#closing;
  }
}
