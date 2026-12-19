# DR-T13: a seeded generator of regex differential-fuzz corpora (cases of tests/fixtures/dr/pin.mjs).
#   python3 gen_fuzz.py <kind> <seed> <count> <out.json>
# kinds: escape digits digits0 c quant named class rand tame (and u<kind>: the same with the flag u added) (the independent reviewer's generator of
# DR-T12F1R / R9, one family of Annex B and `u` syntax each), annexb (random tokens of the Annex B
# differential fuzz of DR-T9, with subjects built from the tokens), multi (patterns holding several
# errors at once: the message Node throws is the first one V8 finds, and the runtime must name the same).
# Everything is drawn from random.Random(seed), so a (kind, seed, count) is one corpus.
import itertools
import json
import random
import sys

kind=sys.argv[1]; seed=int(sys.argv[2]); n=int(sys.argv[3]); outpath=sys.argv[4]
# `u<kind>` is the same family with the flag u added to every case (the grammar of the `u` mode)
add_u = kind[0]=="u" and kind[1:] in ("escape","digits","digits0","c","quant","named","class","rand","tame","annexb","scan")
if add_u: kind=kind[1:]
random.seed(seed)
FL=[a for k in range(6) for a in [''.join(c) for c in itertools.combinations("gimsy",k)]] if False else None
allf=[]
for m in range(32):
    allf.append(''.join(c for i,c in enumerate("gimsy") if m>>i&1))
def subjs(p, extra=()):
    chars=set(p)|set("ab1289-_]}{ \\cAZ\n")|set(extra)
    for v in (0,1,2,3,7,8,9,10,13,27,28,31,32,63,64,65,127,255,0x1f,0x3f,0x40,0x100,0x212a):
        chars.add(chr(v))
    chars=sorted(chars); out=["","a","8","\\"]
    for _ in range(14):
        out.append("".join(random.choice(chars) for _ in range(random.randint(1,6))))
    # each single char, sampled
    out+= [random.choice(chars) for _ in range(6)]
    return out
cases=[]
def add(p,f=None,extra=(),seq=None):
    fl=f if f is not None else random.choice(allf)
    c={"p":p,"f":fl,"seq":seq if seq is not None else subjs(p,extra)}
    if "y" in fl and random.random()<.3: c["li"]=random.randint(0,2)
    cases.append(c)
if kind=="escape":  # \X for every code 0..300 + selected, outside/inside class, w/ and w/o names/groups
    cps=list(range(0,160))+[0x2028,0x2029,0x212a,0x17f,0xe9,0x100,0xd800,0xdc00,0x1f600]
    for cp in cps:
        ch=chr(cp)
        for tpl in ["\\%s","[\\%s]","[^\\%s]","(a)\\%s","(?<n>a)\\%s","(?<n>a)[\\%s]","[\\%s-z]","[a-\\%s]","\\%s*","\\%s{2}","(?:\\%s|b)"]:
            add(tpl%ch, extra=[ch])
elif kind=="digits":
    for ng in range(0,13):
        for after in (0,1):
            for num in list(range(0,130))+[255,256,377,378,400,777,999,4294967296,65535,65536,65537,99999]:
                for tpl in ["%s","[%s]","[\\0-%s]"]:
                    if "[\\0-" in tpl: continue
                    esc=tpl%("\\%d"%num)
                    g="(a)"*ng
                    p=(esc+g) if after else (g+esc)
                    if random.random()<.25: add(p, extra="01234567")
elif kind=="digits0":
    for a in ["\\0","\\00","\\000","\\0000","\\01","\\07","\\08","\\09","\\012","\\018","\\037","\\040","\\0377","\\0400","\\00a","\\0A"]:
        for tpl in ["%s","[%s]","[%s-\\x7f]","[\\x00-%s]","(a)%s","%s+","(?<n>a)%s","[^%s]"]:
            add(tpl%a)
elif kind=="c":
    for cp in list(range(0,256))+[0x2028,0x212a,0x100,0x1f600,0xd800]:
        ch=chr(cp)
        for tpl in ["\\c%s","[\\c%s]","[^\\c%s]","[\\c%s-z]","[a-\\c%s]","\\c%s*","(?<n>a)\\c%s","[\\c%s\\c%s]","a\\c%s{2}","[\\c%s-\\c%s]"]:
            add(tpl.replace("%s",ch) , extra=[ch])
        for tpl in ["\\c","[\\c","[\\c]","\\c]","[\\c-a]","[\\c\\]"]:
            pass
    for p in ["\\c","[\\c]","[\\c","\\","[\\","\\c\\c1","[\\c\\c1]","\\c(","\\c)","\\c|a","[\\c-\\c]","[\\c1-\\c9]","[\\c_-\\c_]","\\c*","\\c{2}","\\c+?","[\\c","\\ca\\cA","\\c1\\c2","\\\\c","a\\\\cJ"]:
        for f in allf[::7]: add(p,f)
elif kind=="quant":
    atoms=["a","(a)","(?:a)","(?=a)","(?!a)","(?<=a)","(?<!a)","(?=(a))","(?!(a))","(?<=(a))","\\b","\\B","^","$","\\1","\\k<n>","(?<n>a)\\k<n>","[a]","\\d","\\8","\\0","\\c","]","}","{","\\x","\\u","\\k","\\a","(?=a)(?=b)","(a)\\1","(?:)","()","(|a)","\\cA", ".", "[]", "[^]", "(?i:a)", "(?-i:a)", "\\u{61}", "\\p{L}"]
    qs=["*","+","?","*?","+?","??","{0}","{1}","{2}","{0,}","{1,}","{2,}","{0,1}","{0,2}","{1,2}","{2,1}","{,2}","{,}","{}","{1,2,3}","{ 1}","{1 }","{1,2 }","{a}","{1a}","{0,0}","{","{1","{1,","{1,2","}","a{1}{2}","{2}{3}","{1}?","{1}*","**","*+","?*","+{1}","{1}+", "?{1}","*{2}"]
    for at in atoms:
        for q in qs:
            add(at+q, extra="ab")
            if random.random()<.1: add("x"+at+q+"y")
    # DR-T15: counts past what any subject could meet, on bodies that run out of subject, that match
    # only the empty string (`(?:){4294967295}` answers `['']` at once in Node) or that are fixed
    # width. A body that may be empty and is not only empty (`(|a)`, `(a?)`) is left out: Node throws
    # a RangeError there and the engine refuses, which a short corpus does not need to repeat.
    huge=["{4294967295}","{2147483648}","{99999999999}","{0,4294967295}","{4294967295,}","{1,99999999999}","{3,4294967295}","?{4294967295}"]
    bodies=["a","(a)","(?:a)","[ab]","(?=a)","(?!a)","(?<=a)","(?<!a)","(?=(a))","(?:(?=a))","\\b","\\B","^","$","(?:)","()","(?:^)","((?=a))","(?:a|b)","(a|b)","(?:ab)","a{0}","\\1"]
    for at in bodies:
        for q in huge:
            add(at+q, extra="ab")
            if random.random()<.3: add("x"+at+q+"y")
elif kind=="scan":
    # DR-T15: the engine's skips (a required character, a leading greedy run, a leading `^`, a leading
    # literal): patterns that start with a repeat, a literal or an anchor, over subjects made of runs.
    heads=["a*","a+","[^x]+","[^x]*","\\d+","\\w*","\\s+","[ab]+","[a-c]*",".*",".+","(a*)","(a+)","([^x]+)","(?:a)*","a{2,}","[^x]{2,}","a*?","a+?","(?:[ab])+","a{0,3}","[^]*","[^x]+?","\\D+","(?<n>a+)","x*","a","ab","^","^a*","^[^x]+","\\b","(?=a)","(?<=a)","$"]
    tails=["y","b","x","\\d","c$","(?=y)","(?!a)","\\b","$","^","y\\b","(y)","[yz]","\\1","\\k<n>","(?<=a)y","y*","a","ab","","|y","(?:y|b)","[^a]","y{2}","\\B","(?=a*y)","(?<!a)y"]
    alpha="aaaabxy1 c\n\u00e9\U0001f600\ud83d\ude00"
    def run_subject():
        out=[]
        for _ in range(random.randint(1,5)):
            ch=random.choice(alpha); out.append(ch*random.choice((1,1,2,3,5,12,40)))
        return "".join(out)
    for h in heads:
        for t in tails:
            if random.random()<.5:
                add(h+t, seq=[""]+[run_subject() for _ in range(15)])
elif kind=="named":
    pre=["","(?<n>a)","(?<n>a)(?<m>b)","(a)","(?<n>"," (?<n>a)","[(?<n>a)]","(?:(?<n>a)|(?<m>b))"]
    mids=["\\k","\\k<","\\k<n","\\k<n>","\\k<m>","\\k<x>","\\k<>","\\k<1>","\\k<n>*","\\k<n>{2}","[\\k]","[\\k<n>]","\\\\k<n>","\\k<n","\\k<\\u006e>","\\k<n\\u{61}>","(?<=\\k<n>)","(?=\\k<n>)","\\kk","\\k<n>\\k<n>","\\k{1}","\\k+","\\k?","\\k<𝒜>","\\k<a\\u{1d4d0}>","(?<𝒜>a)\\k<𝒜>"]
    post=["","(?<n>a)","(a)","(?<m>b)","(?<m>b)(?<n>c)","(?<n>"]
    for a in pre:
        for b in mids:
            for c in post:
                add(a+b+c, extra="abkn<>")
elif kind=="class":
    items=["a","b","\\d","\\D","\\w","\\W","\\s","\\S","\\b","\\B","\\-","-","]","[","\\]","\\[","^","\\^","\\0","\\1","\\8","\\07","\\c","\\cA","\\c1","\\c_","\\x41","\\u0041","\\u{41}","\\p{L}","\\k","\\a","\\/","\\x","\\u","\\.","\\z","\\é","\\\\","(","|","{","}","."," ","\\n","\\t","\\v","\\f","\\r","\\u212a","\\xe9","é","\\ud83d","\\ude00","\\udc00-\\udfff"]
    for _ in range(n or 6000):
        k=random.randint(0,5)
        body="".join(random.choice(items) for _ in range(k))
        # force many range shapes
        if random.random()<.5 and k>=2:
            i=random.randrange(len(body)) ; 
        form=random.choice(["[%s]","[^%s]","[%s","[%s]]","[]%s]","[^]%s]","[%s]+","a[%s]-b","[%s]*?","[%s-]","[-%s]","[%s]{2}","[%s\\"])%body
        # range-shaped
        if random.random()<.5:
            a=random.choice(items); b=random.choice(items)
            form=random.choice(["[%s-%s]","[^%s-%s]","[%s-%s-a]","[a%s-%s]","[%s-%s%s]"])
            form=form%((a,b,random.choice(items))[:form.count("%s")])
        add(form, extra="ab-]_[")
elif kind=="rand":
    T=["a","b","c","1","2","3","8","9","0","-","_","]","[","[^","{","}","{1}","{,2}","{1,2}","{2,1}","{1","{,","{2,}","\\1","\\2","\\3","\\8","\\9","\\0","\\00","\\07","\\08","\\10","\\11","\\12","\\18","\\377","\\400","\\77","\\c","\\cJ","\\c1","\\c_","\\x1","\\x41","\\xg","\\u12","\\u0041","\\u{61}","\\u{","\\k","\\k<n>","\\k<m>","\\k<","\\p{L}","\\P","\\A","\\-","\\d","\\D","\\w","\\W","\\s","\\b","\\B","(",")","(?:","(?=","(?!","(?<=","(?<!","(?<n>","(?<m>","*","+","?","|",".","^","$","\\/","\\]","\\[","\\{","\\}","\\ ","\\é","\\c-","\\cz","\\c@","\\c[","\\c]","\\c^","\\c\\","\\c0","\\c9","a-b","z-a","\\d-","-\\w","\\b-a","(?=a)","(?=a)*","(?!a)+","(?=a){2}","(?<=a)*","(?<!a)?","(a)","(?<n>b)","\\x","\\u","*?","+?","??","{0}","(?i:","(?-i:","A","B","é","É","\u212a","\\u212a","\\ud83d","\\ude00","😀","\\u{1F600}","\\xe9","\\k<n>*","\\1*","\\2+","(a)\\1","(a)(b)\\2","(a)(b)(c)\\3","\\4","\\5","\\6","\\7","\\0a","\\08","\\09","\\001","\\1a","\\11a","[\\d-a]","[a-\\d]","[\\w-\\d]","[\\s-a]","[\\b-a]","[\\B]","[\\k]","[\\c]","[\\c1]","[\\c_]","[\\0]","[\\00]","[\\8]","[\\1]","[\\10]","[\\377]","[\\400]","[\\p{L}]","[]","[^]","[]]","[^]]","(?<=","(?<=(a))\\1","(?=(a))\\1","\\1(a)","\\2(a)(b)","(a)\\2(b)","\\k<n>(?<n>a)","(?<n>a)\\k<n>","(?<n>a)|(?<m>b)","\\u{110000}","\\u{0}","\\u{a}{2}","\\u{1}","\\u{}","\\u{G}"]
    for _ in range(n or 5000):
        k=random.randint(1,8)
        toks=[random.choice(T) for _ in range(k)]
        add("".join(toks), extra="ab_]")
elif kind=="tame":
    A=[("a",["a"]),("b",["b"]),("]",["]"]),("}",["}"]),("{",["{"]),("{,2}",["{,2}"]),("a{,5}",["a{,5}"]),("a{2,1",["a{2,1"]),("x{1",["x{1"]),
       ("\\8",["8"]),("\\9",["9"]),("\\0",["\x00"]),("\\07",["\x07"]),("\\08",["\x008"]),("\\00",["\x00"]),("\\012",["\n"]),("\\18",["\x018"]),("\\377",["\xff"]),("\\400",[" 0"]),("\\78",["\x078"]),("\\1",["\x01","a"]),("\\2",["\x02","b","aa"]),("\\3",["\x03"]),("\\10",["\x08","a"]),("\\11",["\t"]),
       ("\\c",["\\c","\\"]),("\\cJ",["\n"]),("\\cj",["\n"]),("\\c1",["\\c1"]),("\\c_",["\\c_"]),("\\c-",["\\c-"]),("\\c@",["\\c@"]),("\\c[",["\\c["]),
       ("[\\c1]",["\x11","\\","c","1"]),("[\\c_]",["\x1f","c","\\","_"]),("[\\c]",["\\","c"]),("[\\cJ]",["\n"]),("[\\c-a]",["\\","c","-","a","b"]),("[\\c1-\\c9]",["\x11","\x15","\x19"]),("[\\8]",["8"]),("[\\1]",["\x01"]),("[\\07]",["\x07"]),("[\\0]",["\x00"]),
       ("\\x1",["x1"]),("\\x41",["A"]),("\\u12",["u12"]),("\\u{2}",["uu"]),("\\u{61}",["u"*61]),("\\k",["k"]),("\\k<n>",["k<n>"]),("\\A",["A"]),("\\-",["-"]),("\\_",["_"]),("\\p{L}",["p{L}","p"]),("\\P",["P"]),("\\ ",[" "]),
       ("[\\d-a]",["1","-","a","b"]),("[a-\\d]",["1","-","a","b"]),("[\\w-\\d]",["-","a"]),("[\\s-a]",[" ","-","a"]),("[a-c]",["b"]),("[]",["a"]),("[^]",["a","\n"]),("[]]",["]"]),("[^]]",["a"]),("[\\b]",["\x08"]),("[\\B]",["B"]),("[\\-a]",["-","a"]),("[a\\-c]",["b","-"]),
       ("(?=a)",[""]),("(?=a)*",[""]),("(?=a)+",[""]),("(?=a){2}",[""]),("(?=a)?",[""]),("(?!b)*",[""]),("(?!b)+",[""]),("(?=(a))*",[""]),("(?=(a))+",[""]),("(?=(a)){2,3}",[""]),("(?!(a))+",[""]),("(?=(a)|b)*",[""]),("(?=()){0}",[""]),
       ("(?<=a)",[""]),("(?<!a)",[""]),("(?:a|b)",["a","b"]),("(a)",["a"]),("(b)",["b"]),("(a|)",["a",""]),("(a)|(b)",["a","b"]),("a*",["aaa",""]),("a+",["a","aa"]),("a?",["a",""]),("a{1,2}",["a","aa"]),("(?:^)*",[""]),("()*",[""]),("(a*)*",["a","aa"]),("(?:a*)+?",["aa"]),
       ("\\1*",["a",""]),("\\2?",["b",""]),("\\b",[""]),("\\B",[""]),("^",[""]),("$",[""]),(".",["a","\n"]),("\\d",["1"]),("\\w",["_","a"]),("\\W",["-"]),("\\s",[" "]),("\\S",["a"]),
       ("(?<n>a)",["a"]),("(?<n>a)\\k<n>",["aa"]),("\\k<n>(?<n>a)",["a"]),("(?i:a)",["a","A"]),("(?-i:a)",["a","A"]),("(?i:[a-z])",["B","b"]),("[^a]",["b","A"]),("é",["é","É"]),("\\xe9",["é","É"]),("\u212a",["k","K","\u212a"]),("[\\u00e0-\\u00ff]",["é","É"]),("\\u{e9}",["u"])]
    for _ in range(n or 4000):
        k=random.randint(1,6)
        parts=[random.choice(A) for _ in range(k)]
        # random wrapping to move groups before/after backrefs
        if random.random()<.3:
            parts.insert(random.randint(0,len(parts)),(random.choice(["(a)","(a)(b)","(?<n>a)","()"]),["a","ab",""]))
        if random.random()<.2:
            i=random.randrange(len(parts)); q=random.choice(["*","+","?","{2}","{0,1}","{1,}","*?","{2,1}","{,2}"]); parts[i]=(parts[i][0]+q,parts[i][1]*2+[""])
        p="".join(x[0] for x in parts)
        if random.random()<.25: p=random.choice(["(?:%s)","(%s)","(?=%s)","(?!%s)","(?<=%s)","%s|a","a|%s","(?:%s)*","(?:%s)+"])%p
        fl=random.choice(allf)
        sj=[]
        for _ in range(16):
            sj.append("".join(random.choice(x[1]) for x in parts))
        for _ in range(6):
            sj.append("".join(random.choice(random.choice(parts)[1]) if random.random()<.5 else random.choice("ab\n]{ ") for _ in range(random.randint(0,7))))
        c={"p":p,"f":fl,"seq":sj+["x"+sj[0]+"y",""]}
        if "y" in fl and random.random()<.3: c["li"]=random.randint(0,2)
        cases.append(c)


ANNEXB_T = ["a","b","c","1","8","9","-","_","]","[","[^","{","}","{1}","{,2}","{1,2}","{2,1}","{1","{2,}","\\1","\\2","\\3","\\8","\\9","\\0","\\00","\\07","\\08","\\10","\\18","\\377","\\400","\\77","\\c","\\cJ","\\c1","\\c_","\\x1","\\x41","\\xg","\\u12","\\u0041","\\u{61}","\\u{","\\k","\\k<n>","\\k<","\\p{L}","\\P","\\A","\\-","\\d","\\D","\\w","\\W","\\s","\\b","\\B","(",")","(?:","(?=","(?!","(?<=","(?<!","(?<n>","(?<m>","*","+","?","|",".","^","$","\\/","\\]","\\[","\\{","\\ ","\\\u00e9","\\c-","\\cz","\\cZ","\\c@","a-b","z-a","\\d-","-\\w","\\b-a","(?=a)","(a)","(?<n>b)","\\x","\\u","*?","+?","??","{0}","{0,0}","{3}","(?i:","(?-i:","(?s:","(?m:","(?i-s:","A","B","\u00e9","\u00c9","\u212a","\\u212a","[\\u00e0-\\u00ff]","[A-Z]","\\xe9"]
ANNEXB_S = ["A","B","\u00c9","\u212a","\r","a","b","1","8","-","_","]","[","{","}",",","\\","c","x","u","k","p","L","0","\x01","\x07","\x08","\x1f","\n","\x02","\x00","ab","aab","a{,2}","a{1","{1}","\\c","\\c1","u"*61,"a\x02","(a)","Z","\u00e9","\x7f","\u0100","\U0001F600"]
if kind=="annexb":
    for _ in range(n):
        toks=[random.choice(ANNEXB_T) for _ in range(random.randint(1,7))]
        p="".join(toks); fl=random.choice(allf)
        seqs=[random.choice(ANNEXB_S)+random.choice(ANNEXB_S) for _ in range(3)]
        seqs+=["".join(random.choice(ANNEXB_S) for _ in range(random.randint(0,5))) for _ in range(3)]
        seqs+=["".join(random.choice(ANNEXB_S) if random.random()<.5 else (t if len(t)==1 else "") for t in toks) for _ in range(8)]
        c={"p":p,"f":fl,"seq":seqs}
        if "y" in fl and random.random()<0.3: c["li"]=random.randint(0,2)
        cases.append(c)

# multi: several errors in one pattern, over valid atoms; compared on the message alone (op "new")
MULTI_BAD = ["(", ")", "*", "+", "?", "{2,1}", "{1", "a**", "[b-a]", "[", "]", "\\", "\\k<x>", "(?<n>", "(?<n>a)(?<n>b)",
             "\\u{110000}", "\\c", "\\u{", "(?i", "(?<1>a)", "(?<=a)*", "(?=a)*", "\\8", "\\1", "\\p{", "\\u12",
             "[\\d-a]", "(?z:a)", "(?i-i:a)", "(?:", "(?<>a)", "{", "}", "\\-", "\\a", "\\A", "[\\c1]", "x{2,1}?",
             "\\k", "(?<a>b)\\k<c>", "\\00", "\\x1", "(?-:a)", "(?im-:a)", "a{99999999999,1}", "|*", "(*)", "(?=)+"]
MULTI_OK = ["a", "b", "(a)", "(?:b)", "[a-c]", "\\d", "\\w+", "x?", "(?<g>z)", ".", "^", "$", "a|b", "\\b", "(?=a)", "\\u{61}", "\\x41", "[^a]", "\\n", "\\1"]
MULTI_FLAGS = ["", "u", "g", "i", "s", "m", "y", "d", "gu", "iu", "gi", "su", "mu", "yu", "du"]
if kind=="multi":
    for _ in range(n):
        parts=[]
        for _ in range(random.randint(2,6)):
            parts.append(random.choice(MULTI_BAD) if random.random()<0.55 else random.choice(MULTI_OK))
        if sum(1 for q in parts if q in MULTI_BAD)<2:
            parts.insert(random.randint(0,len(parts)), random.choice(MULTI_BAD))
        cases.append({"p":"".join(parts),"f":random.choice(MULTI_FLAGS),"op":"new"})

if n and kind in ("escape","digits","digits0","c","quant","named","class","rand","tame","scan") and len(cases)>n:
    random.shuffle(cases); cases=cases[:n]

if add_u:
    for c in cases:
        c["f"]="".join(sorted(set(c["f"]+"u"), key="dgimsuy".index))

json.dump(cases,open(outpath,"w"),ensure_ascii=True)
