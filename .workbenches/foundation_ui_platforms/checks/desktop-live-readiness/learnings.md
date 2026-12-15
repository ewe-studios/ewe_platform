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

## Worker capacity during the Server hold

The Windows native client has a blocking response-header path.
A waiting action and the server-sent event read can occupy two task workers.
The fixture runs in a separate process. The status probe still needs a worker in the desktop client.
In each failed Windows run, the probe progresses when the waiting action hits its read deadline.

The macOS regression holds two workers and sends the same fixture status request.
The test drives its assertions outside the pool.
The desktop overlap case uses the same pool configuration as that regression.
The extra capacity applies only to the overlap client. The Server still holds the completed reply.

The hosted Windows run confirms both files-first cases before the existing read deadline.
The status probe and file publication finish while the action reply is held.
[Windows job 152095480427](https://github.com/ewe-studios/ewe_platform/actions/runs/49407054760/job/152095480427)
