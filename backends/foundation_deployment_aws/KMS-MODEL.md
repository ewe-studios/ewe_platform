# Generate the AWS key service messages

The Amazon Web Services (AWS) Key Management Service (KMS) publishes a Smithy service model.
The generator uses the fields that the test provider sends or reads for three operations.
Those operations are CreateKey, ScheduleKeyDeletion, and DescribeKey.
The provider still uses the existing signed Hypertext Transfer Protocol (HTTP) client.

## Source and license

The source is AWS KMS version `2014-11-01` at commit `b9e87f8f5cd7416169cd7d99811606cb70337358`.
Its Secure Hash Algorithm 256-bit (SHA-256) digest is
`169c2b5eca9b7da0185137e2700b8bacf18bf31432e65211dbe3bf6b6f7216c8`.
AWS distributes the model under Apache License 2.0.
The license and notice are in [model-license](model-license/).
[Official model](https://github.com/aws/api-models-aws/blob/b9e87f8f5cd7416169cd7d99811606cb70337358/models/kms/service/2014-11-01/kms-2014-11-01.json)

## Refresh and verify

Run these commands from the repository root. The model download is an explicit refresh step.
Normal builds use the checked-in generated module and need no model download.

```bash
mkdir -p .tmp
curl --fail --silent --show-error --location \
  https://raw.githubusercontent.com/aws/api-models-aws/b9e87f8f5cd7416169cd7d99811606cb70337358/models/kms/service/2014-11-01/kms-2014-11-01.json \
  --output .tmp/aws-kms-model.json
python3 backends/foundation_deployment_aws/scripts/generate_kms_types.py .tmp/aws-kms-model.json
python3 backends/foundation_deployment_aws/scripts/generate_kms_types.py --check .tmp/aws-kms-model.json
```

The generator checks the source size and digest before it reads any model fields.
The check command fails if the generated Rust file differs.
Run the `live::` filter in the `foundation_deployment_aws` `kms_tests` target.
The tests use a fake provider and make no requests to AWS.
