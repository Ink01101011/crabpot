interface Ev {
  type: string;
  id?: string;
}

function before(events: Ev[], id: string, at: number): string {
  let e;
  do e = events[--at];
  while (e?.type === "move" && e.id === id);
  return e === undefined ? "none" : `${e.type}@${at}`;
}

export function probe(): string {
  const events: Ev[] = [
    { type: "resolved" },
    { type: "move", id: "x" },
    { type: "move", id: "x" },
    { type: "raised" },
  ];
  let n = 0;
  do {
    n += 2;
  } while (n < 5);
  let once = 0;
  do once++;
  while (false);
  return JSON.stringify([before(events, "x", 3), before(events, "y", 3), before(events, "x", 1), before(events, "x", 0), n, once]);
}
