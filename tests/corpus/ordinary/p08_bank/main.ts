class InsufficientFunds extends Error {
  balance: number; wanted: number;
  constructor(balance: number, wanted: number) {
    super(`insufficient: have ${balance}, want ${wanted}`);
    this.name = 'InsufficientFunds';
    this.balance = balance; this.wanted = wanted;
  }
}
type Entry = Readonly<{ type: string; amount: number; at: string }>;
class Account {
  #balance = 0;
  #history: Entry[] = [];
  owner: string;
  constructor(owner: string) { this.owner = owner; }
  get balance() { return this.#balance; }
  get history() { return this.#history; }
  private record(type: string, amount: number) {
    this.#history.push(Object.freeze({ type, amount, at: new Date(Date.UTC(2026, 0, this.#history.length + 1)).toISOString().slice(0, 10) }));
  }
  deposit(amount: number) {
    if (!(amount > 0)) throw new RangeError('bad amount ' + amount);
    this.#balance += amount; this.record('dep', amount); return this;
  }
  withdraw(amount: number) {
    if (amount > this.#balance) throw new InsufficientFunds(this.#balance, amount);
    this.#balance -= amount; this.record('wd', amount); return this;
  }
}
class Savings extends Account {
  rate = 0.05;
  accrue() { const i = Math.round(this.balance * this.rate * 100) / 100; if (i) this.deposit(i); return i; }
  withdraw(amount: number) {
    if (this.history.filter((h) => h.type === 'wd').length >= 2) throw new Error('limit');
    return super.withdraw(amount);
  }
}
class Bank {
  accounts = new Map<string, Account>();
  open(owner: string, Kind: typeof Account = Account) {
    const a = new Kind(owner);
    this.accounts.set(owner, a);
    return a;
  }
  transfer(from: string, to: string, amount: number) {
    const a = this.accounts.get(from), b = this.accounts.get(to);
    if (!a || !b) return 'missing';
    try { a.withdraw(amount); b.deposit(amount); return 'ok'; }
    catch (e) {
      if (e instanceof InsufficientFunds) return `${e.name}(${e.wanted - e.balance})`;
      throw e;
    } finally { this.log.push(`${from}>${to}:${amount}`); }
  }
  log: string[] = [];
}
export function probe() {
  const bank = new Bank();
  const ann = bank.open('ann');
  const bo = bank.open('bo', Savings) as Savings;
  const hist = ann.history;
  ann.deposit(100).withdraw(30);
  bo.deposit(1000);
  const out: unknown[] = [hist.length, hist === ann.history];
  for (const [f, t, n] of [['ann', 'bo', 50], ['ann', 'bo', 50], ['bo', 'ann', 1], ['bo', 'ann', 2], ['bo', 'ann', 3], ['ann', 'zed', 1], ['ann', 'bo', -5], ['ann', 'bo', NaN]] as const) {
    try { out.push(bank.transfer(f, t, n)); } catch (e: any) { out.push(e.name + ' ' + e.message); }
  }
  out.push(bo.accrue(), ann.balance, bo.balance, bank.log, hist);
  try { (hist[0] as any).amount = 1; out.push('mutated'); } catch (e: any) { out.push(e.constructor.name, e.message); }
  const total = [...bank.accounts.values()].reduce((s, { balance }) => s + balance, 0);
  const byType = Object.groupBy([...bank.accounts.values()].flatMap((a) => a.history), (h) => h.type);
  out.push(total, Object.keys(byType), byType.wd?.map((h) => h.amount), bo instanceof Account, ann instanceof Savings, String(new InsufficientFunds(1, 2)));
  return JSON.stringify(out);
}
