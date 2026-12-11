"""Check DNS, certificate validation, and an HTTPS response inside a guest."""

import http.client
import signal
import socket
import ssl
import sys
from urllib.parse import urlsplit


def alarm(_signum, _frame):
    raise TimeoutError("guest internet check deadline elapsed")


def main():
    url = urlsplit(sys.argv[1])
    if url.scheme != "https" or not url.hostname:
        sys.exit("An HTTPS URL with a host name is required.")

    signal.signal(signal.SIGALRM, alarm)
    signal.alarm(25)
    try:
        addresses = socket.getaddrinfo(
            url.hostname, url.port or 443, type=socket.SOCK_STREAM
        )
        if not addresses:
            sys.exit("Guest DNS returned no addresses.")
    except OSError as error:
        sys.exit(f"Guest DNS resolution failed: {error}")
    print(f"Guest DNS resolved {url.hostname}.", flush=True)

    connection = http.client.HTTPSConnection(
        url.hostname, url.port or 443, timeout=10, context=ssl.create_default_context()
    )
    try:
        try:
            connection.connect()
        except ssl.SSLCertVerificationError as error:
            sys.exit(f"Guest certificate validation failed: {error}")
        except OSError as error:
            sys.exit(f"Guest secure connection failed: {error}")
        print(f"Guest validated the public certificate for {url.hostname}.", flush=True)

        try:
            path = url.path or "/"
            if url.query:
                path += f"?{url.query}"
            connection.request("GET", path)
            response = connection.getresponse()
            expected = response.status == 200 and b"Example Domain" in response.read(4096)
        except (OSError, http.client.HTTPException) as error:
            sys.exit(f"Guest HTTP request failed: {error}")
        if not expected:
            sys.exit(f"Guest HTTP received an unexpected response, status {response.status}.")
        print(f"Guest HTTPS returned the expected response from {url.hostname}.", flush=True)
    finally:
        connection.close()
        signal.alarm(0)


if __name__ == "__main__":
    main()
