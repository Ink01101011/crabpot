export class K extends Error { static tag = 'k'; static make(): K { return new K('m') } static get g(): number { return 4 } v(): number { return 1 } }
export class L extends Error { static make(): number { return 7 } }
