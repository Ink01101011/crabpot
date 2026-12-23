let seen = 'none';
async function work(): Promise<string> {
  class Job {
    name(): string {
      return 'job';
    }
  }
  const j = new Job();
  seen = j.name();
  const v = await Promise.resolve(j.name());
  return v + '!';
}
export function probe(): string {
  work();
  return seen;
}
