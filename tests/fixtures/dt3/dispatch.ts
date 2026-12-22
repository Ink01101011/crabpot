class Clock {
  getFullYear(): number {
    return 1234;
  }
  getMonth(): number {
    return 5;
  }
  getDate(): number {
    return 7;
  }
}

function read(x: any): string {
  return String(x.getFullYear()) + "-" + String(x.getMonth()) + "-" + String(x.getDate());
}

export function probe(): void {
  console.log(read(new Clock()));
  console.log(read(new Date(Date.UTC(2026, 11, 21, 10, 0, 0))));
  console.log(read({ getFullYear: () => 1, getMonth: () => 2, getDate: () => 3 }));
}
