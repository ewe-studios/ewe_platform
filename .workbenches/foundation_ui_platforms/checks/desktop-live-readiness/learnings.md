# Desktop live acceptance findings

The desktop window can request a viewport update before a named scenario action.
The action driver waits only while that window reports a pending reply.
It stops on invalid targets and dispatches each named action once.

A separate Server fixture process lets the language-first cases finish on Windows.
The files-first control request still blocks until the language reply is ready.
Both Windows files-first runs reach the request timeout before the fixture records the hold.
The new probe returns a pending status without holding the control connection.
The successful status still requires the signal from the held language reply.

The Local test can install the reply hold and start its named action in one window update.
This prevents an unrelated action from taking the hold between those steps.
The test still rejects a second action while it holds the language reply.
