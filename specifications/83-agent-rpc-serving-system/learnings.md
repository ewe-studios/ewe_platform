# Learnings

## Verify the distinct owner boundary

A successful second create cannot prove that the first create succeeded.
The fixture checks both responses and reads both Durable Object identifiers from the instance index.
The model stub observes the actual prompt histories on the local Worker.
History for the second owner contains its own marker and no marker from the first owner.
[Issue #987](https://github.com/ewe-studios/ewe_platform/issues/987)

## Feature 00 T7 Worker ingress

Distinguish an HTTP response from the Worker from a provider error in its event stream.
The example gate returns HTTP 401 for an unauthorized request.
The error response from the outer path carried no gate marker.
Read only the first 256 error bytes and record the known markers.
Keep both example rows open until the authorized ingress returns the expected stream.
