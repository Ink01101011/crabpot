export interface Shape {
  sides: number;
}

export type Name = string;

export type Both = number;
export const Both = 1;

export const unit = 1;

export function area(s: Shape): number {
  return s.sides * unit;
}
