// Workerd can add a runtime hash before the name configured by the fixture.
export function fixtureContainerName(runId, name, proxy = false) {
  if (!/^[1-9][0-9]*-[a-f0-9]{16}$/.test(runId)) return false;
  const role = proxy ? "-proxy" : "";
  const pattern = new RegExp(
    `^/?workerd-(?:[a-f0-9]{16}-)?sandbox-class-fixture-${runId}-(?:SandboxDo|AlternateSandboxDo)-[a-f0-9]{64}${role}$`,
  );
  return pattern.test(name);
}

export function fixtureProxyIds(runId, rows) {
  return rows.split("\n").filter(Boolean).flatMap((row) => {
    const [id, image, name] = row.split(" ");
    if (!/^[a-f0-9]{12,64}$/.test(id)
        || !/^cloudflare\/proxy-everything:[^\s]+$/.test(image)
        || !fixtureContainerName(runId, name, true)) return [];
    return [id];
  });
}
