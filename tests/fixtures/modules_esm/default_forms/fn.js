export default function greet(name) {
  return 'hi ' + name;
}

export const twice = (name) => greet(name) + ', ' + greet(name);
