// J105-HP3: Node's answers for the fixtures (node run.mjs > <name>.node.txt, one line per module).
import { probe as withre } from "./withre.ts";
import { probe as plain } from "./plain.ts";
console.log(JSON.stringify(withre()));
console.log(JSON.stringify(plain()));
