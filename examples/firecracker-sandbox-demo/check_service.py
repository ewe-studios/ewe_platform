"""Check a running Python service from inside its guest."""

import http.client
import sys
import time


def main():
    label, port = sys.argv[1:]
    deadline = time.monotonic() + 10
    last_error = "no response"
    while time.monotonic() < deadline:
        connection = http.client.HTTPConnection("127.0.0.1", int(port), timeout=1)
        try:
            connection.request("GET", "/identity")
            response = connection.getresponse()
            if response.status != 200 or response.read(128) != f"{label}\n".encode():
                sys.exit(f"Guest service returned an unexpected reply for {label}.")
            print(f"Guest loopback returned {label}.")
            return
        except (OSError, http.client.HTTPException) as error:
            last_error = error
        finally:
            connection.close()
        time.sleep(0.1)
    sys.exit(f"Guest service startup failed for {label}: {last_error}")


if __name__ == "__main__":
    main()
