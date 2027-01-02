"""Exercise the demo deploy task with an offline Wrangler fixture.

See backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md.
"""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib
import unittest


DEMO = Path(__file__).resolve().parents[1]
WRANGLER = '''#!/usr/bin/env python3
import json, os, sys, tomllib
from pathlib import Path
args = sys.argv[1:]
config = Path(args[args.index('--config') + 1])
values = tomllib.loads(config.read_text())
record = [args[0], str(config), values['name'], values['containers'][0]['name'],
          values['vars']['AGENT_RPC_PUBLIC_URL']]
with open(os.environ['FIXTURE_CALLS'], 'a') as calls:
    calls.write(json.dumps(record) + '\\n')
if args[0] == 'deploy':
    if os.environ['FIXTURE_DEPLOY_FAILS'] == 'yes':
        sys.exit(17)
    print(values['vars']['AGENT_RPC_PUBLIC_URL'])
else:
    sys.stdin.read()
'''


class DeployNames(unittest.TestCase):
    def test_named_deploy_and_secret_use_separate_configuration(self):
        self.check_deploy('ewe-sandbox-demo-isolated')

    def test_default_deploy_uses_persistent_configuration(self):
        self.check_deploy('ewe-sandbox-demo', default=True)

    def test_failed_deploy_removes_only_the_temporary_configuration(self):
        self.check_deploy('ewe-sandbox-demo-isolated', failure=True)

    def check_deploy(self, name, *, default=False, failure=False):
        task = tomllib.loads((DEMO / 'mise.toml').read_text())['tasks']['deploy']['run']
        original = (DEMO / 'wrangler.toml').read_bytes()
        original_config = tomllib.loads(original.decode())
        original_url = original_config['vars']['AGENT_RPC_PUBLIC_URL']
        url = original_url.replace('https://ewe-sandbox-demo.', f'https://{name}.', 1)
        with tempfile.TemporaryDirectory() as scratch:
            folder = Path(scratch)
            (folder / 'wrangler.toml').write_bytes(original)
            executable = folder / 'wrangler'
            executable.write_text(WRANGLER)
            executable.chmod(0o755)
            calls_file = folder / 'calls.jsonl'
            env = {
                'PATH': f'{folder}:{os.environ["PATH"]}',
                'HOME': scratch,
                'CLOUDFLARE_ACCOUNT_ID': 'fixture-account',
                'OPENROUTER_API_KEY': 'fixture-secret',
                'FIXTURE_CALLS': str(calls_file),
                'FIXTURE_DEPLOY_FAILS': 'yes' if failure else 'no',
            }
            if not default:
                env['EWE_DEMO_NAME'] = name
            process = subprocess.run(
                ['bash', '-c', task], cwd=folder, env=env, capture_output=True,
                text=True, timeout=12,
            )
            self.assertEqual(process.returncode, 17 if failure else 0, process.stderr)
            calls = [json.loads(line) for line in calls_file.read_text().splitlines()]
            self.assertEqual([call[0] for call in calls], ['deploy'] if failure else ['deploy', 'secret'])
            self.assertEqual({call[1] for call in calls}, {calls[0][1]})
            self.assertTrue(all(call[2:] == [name, name + '-container', url] for call in calls))
            self.assertEqual(calls[0][1] == 'wrangler.toml', default)
            self.assertEqual(list(folder.glob('*.toml')), [folder / 'wrangler.toml'])
            self.assertEqual((folder / 'wrangler.toml').read_bytes(), original)


if __name__ == '__main__':
    unittest.main()
