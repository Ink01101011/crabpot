class MapNode { constructor(schema) { this.schema = schema; this.t = 'map'; } }
class SeqNode { constructor(schema) { this.schema = schema; this.t = 'seq'; } }
const tags = [{ tag: 'm', nodeClass: MapNode }, { tag: 's', nodeClass: SeqNode }];
export function probe() { const out = []; for (const tag of tags) { const NodeClass = tag.nodeClass; const n = new NodeClass('core'); out.push(n.t + ':' + n.schema + ':' + (n instanceof tag.nodeClass)); } return out.join('|'); }
