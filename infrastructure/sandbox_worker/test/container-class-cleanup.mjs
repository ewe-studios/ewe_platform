// Workerd can add a runtime hash before the name configured by the fixture.
export function fixtureContainerName(pid, name, proxy = false) {
  const role = proxy ? "-proxy" : "";
  const pattern = new RegExp(
    `^/?workerd-(?:[a-f0-9]{16}-)?sandbox-class-fixture-${pid}-(?:SandboxDo|AlternateSandboxDo)-[a-f0-9]{64}${role}$`,
  );
  return pattern.test(name);
}

export function fixtureProxyIds(pid, rows) {
  return rows.split("\n").filter(Boolean).flatMap((row) => {
    const [id, image, name] = row.split(" ");
    if (!/^[a-f0-9]{12,64}$/.test(id)
        || !/^cloudflare\/proxy-everything:[^\s]+$/.test(image)
        || !fixtureContainerName(pid, name, true)) return [];
    return [id];
  });
}
