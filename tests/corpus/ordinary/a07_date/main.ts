class Calendar {
  events: { title: string; start: Date; mins: number }[] = [];
  add(title: string, iso: string, mins = 30) { this.events.push({ title, start: new Date(iso), mins }); return this; }
  end(e: { start: Date; mins: number }) { return new Date(e.start.getTime() + e.mins * 60000); }
  conflicts() {
    const sorted = [...this.events].sort((a, b) => a.start.getTime() - b.start.getTime());
    const out: string[] = [];
    for (let i = 1; i < sorted.length; i++) if (sorted[i].start < this.end(sorted[i - 1])) out.push(`${sorted[i - 1].title}/${sorted[i].title}`);
    return out;
  }
  byDay() {
    const days: Record<string, string[]> = {};
    for (const { title, start } of this.events) (days[start.toISOString().split('T')[0]] ||= []).push(title);
    return days;
  }
}
export function probe() {
  const c = new Calendar().add('standup', '2026-03-02T09:00:00Z', 15).add('review', '2026-03-02T09:10:00.000Z').add('lunch', '2026-03-02T12:00:00+07:00', 60).add('eve', '2026-12-31T23:59:59.999Z', 1);
  const out: unknown[] = [c.conflicts(), c.byDay(), c.events.map((e) => c.end(e).toISOString())];
  const d = new Date(Date.UTC(2024, 0, 31));
  const same = d;
  d.setUTCMonth(1);
  out.push(same.toISOString(), d.getTime(), d.valueOf(), +d, d.getUTCDate(), d.getUTCDay());
  const bad = new Date('not a date');
  out.push(String(bad), bad.getTime(), Number.isNaN(bad.getTime()), JSON.stringify([bad]));
  try { bad.toISOString(); } catch (e) { out.push((e as Error).name, (e as Error).message); }
  const local = new Date(2026, 0, 15, 13, 5, 9);
  out.push(local.getFullYear(), local.getMonth(), local.getHours(), local.toString(), local.toDateString(), local.toLocaleDateString(), local.toLocaleTimeString(), local.getTimezoneOffset());
  out.push(Date.parse('2026-01-01'), new Date(0).toUTCString(), `${new Date(86400000)}`, new Date(2026, 1, 29).getDate(), new Date(c.events[0].start).getTime() === c.events[0].start.getTime());
  return JSON.stringify(out);
}
