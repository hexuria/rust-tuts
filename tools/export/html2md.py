"""Convert the tutorial HTML pages to GitHub markdown. Usage: html2md.py RAWDIR REPO"""
import sys, os, re, html
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bs4 import BeautifulSoup, NavigableString, Tag
from pages import PAGES

RAW, REPO = sys.argv[1], sys.argv[2]
ID2DIR = {i: d for i, _, d in PAGES}

def rel_link(href, here):
    m = re.match(r'https://claude\.ai/artifact/([A-Za-z0-9]+)', href or '')
    if m and m.group(1) in ID2DIR:
        target = ID2DIR[m.group(1)]
        r = os.path.relpath(target, here)
        return (r if r != '.' else '.') + '/README.md'
    return href

RUSTY = re.compile(r'\b(fn|let|struct|enum|impl|use|trait|match|mod|pub|const|static|type|where|loop|while|for|unsafe|macro_rules|extern|async|return)\b|println!|=>|::')

def code_lang(pre):
    if pre.find('span'):
        return 'rust'
    t = pre.get_text()
    if re.search(r'^\s*(error|warning)(\[E\d+\])?:', t, re.M) or re.search(r'^\s*-->', t, re.M):
        return 'text'
    if re.search(r'^\s*\$ ', t, re.M) or t.lstrip().startswith(('cargo ', 'rustc ', 'rustup ')):
        return 'sh'
    if RUSTY.search(t) and ('{' in t or ';' in t):
        return 'rust'
    return 'text'

def fence(pre):
    t = pre.get_text().rstrip('\n')
    lang = code_lang(pre)
    f = '```'
    while f in t: f += '`'
    return f"{f}{lang}\n{t}\n{f}\n"

class Conv:
    def __init__(self, here): self.here = here
    def inline(self, node):
        if isinstance(node, NavigableString):
            s = str(node)
            s = re.sub(r'\s+', ' ', s)
            return s.replace('*', r'\*').replace('_', r'\_') if not self._in_code else s
        if not isinstance(node, Tag): return ''
        n = node.name
        if n == 'code':
            t = node.get_text()
            t = re.sub(r'\s+', ' ', t)
            b = '``' if '`' in t else '`'
            pad = ' ' if '`' in t else ''
            return f"{b}{pad}{t}{pad}{b}"
        inner = ''.join(self.inline(c) for c in node.children)
        if n in ('strong', 'b'): return f"**{inner.strip()}**" if inner.strip() else ''
        if n in ('em', 'i'): return f"*{inner.strip()}*" if inner.strip() else ''
        if n == 'a':
            href = rel_link(node.get('href'), self.here)
            return f"[{inner.strip()}]({href})" if href else inner
        if n == 'br': return '  \n'
        if n == 'span' and 'lvl' in (node.get('class') or []): return f"[{inner.strip()}] "
        return inner
    _in_code = False
    def para(self, node):
        return ''.join(self.inline(c) for c in node.children).strip()

    def blocks(self, node, out):
        for c in node.children:
            if isinstance(c, NavigableString):
                if c.strip(): out.append(re.sub(r'\s+', ' ', str(c)).strip() + '\n')
                continue
            if not isinstance(c, Tag): continue
            self.block(c, out)

    def block(self, c, out):
        n = c.name; cls = c.get('class') or []
        if n in ('style', 'script', 'input', 'meta', 'title', 'head'): return
        if n == 'nav' and 'chips' in ' '.join(cls) or (n == 'nav' and not c.find_parent('footer')):
            # chips nav: table of contents
            links = c.find_all('a')
            if links:
                out.append('**Sections:** ' + ' · '.join(f"[{a.get_text(' ', strip=True)}](#{a.get('href','').lstrip('#')})" if a.get('href','').startswith('#') else self.inline(a) for a in links) + '\n')
            return
        if re.fullmatch(r'h[1-6]', n):
            lvl = int(n[1])
            out.append('#' * lvl + ' ' + self.para(c) + '\n'); return
        if n == 'p':
            if 'kicker' in cls or 'uppercase' in (c.get('style') or ''): out.append(f"*{self.para(c)}*\n"); return
            t = self.para(c)
            if t: out.append(t + '\n')
            return
        if n == 'pre': out.append(fence(c)); return
        if n in ('ul', 'ol'):
            lines = []
            for i, li in enumerate(c.find_all('li', recursive=False), 1):
                sub = []
                parts = []
                for ch in li.children:
                    if isinstance(ch, Tag) and ch.name in ('ul', 'ol', 'pre', 'div'):
                        self.block(ch, sub)
                    else:
                        parts.append(self.inline(ch))
                bullet = f"{i}." if n == 'ol' else '-'
                lines.append(f"{bullet} {''.join(parts).strip()}")
                for s in sub:
                    lines.append('\n'.join('   ' + l if l else l for l in s.rstrip('\n').split('\n')))
            out.append('\n'.join(lines) + '\n'); return
        if n == 'table': out.append(self.table(c)); return
        if n == 'details':
            summ = c.find('summary', recursive=False)
            st = self.para(summ) if summ else 'Details'
            inner = []
            for ch in c.children:
                if ch is summ: continue
                if isinstance(ch, Tag): self.block(ch, inner)
                elif isinstance(ch, NavigableString) and ch.strip(): inner.append(ch.strip() + '\n')
            out.append(f"<details>\n<summary>{html.escape(st)}</summary>\n\n" + '\n'.join(inner) + "\n</details>\n"); return
        if n == 'div' and 'q' in cls: out.append(self.quiz(c)); return
        if n == 'div' and ('note' in cls or 'pit' in cls):
            inner = []; self.blocks(c, inner)
            if not inner or all(not s.strip() for s in inner):
                pass
            txt = '\n'.join(inner).strip() if c.find(['p','pre','ul','ol']) else self.para(c)
            out.append('\n'.join('> ' + l if l else '>' for l in txt.split('\n')) + '\n'); return
        if n == 'div' and 'ex' in cls:
            inner = []; self.blocks(c, inner); out.append('\n'.join(inner)); return
        if n == 'span' and 'tag' in cls: return  # "Section N" label
        if n == 'footer' and not c.find(['p','ul','div','h2','h3']):
            out.append('---\n'); out.append(' · '.join(self.inline(a).strip() for a in c.find_all('a')) + '\n'); return
        if n in ('div', 'section', 'main', 'header', 'footer', 'body', 'html', 'article', 'nav'):
            if n == 'footer': out.append('---\n')
            if n == 'section' and c.get('id'): out.append(f'<a id="{c.get("id")}"></a>\n')
            self.blocks(c, out); return
        if n in ('a', 'code', 'strong', 'em', 'span', 'b', 'i'):
            t = self.inline(c).strip()
            if t: out.append(t + '\n')
            return
        if n == 'hr': out.append('---\n'); return
        # fallback
        t = self.para(c)
        if t: out.append(t + '\n')

    def table(self, t):
        rows = t.find_all('tr')
        if not rows: return ''
        def cell(x): return self.para(x).replace('|', r'\|').replace('\n', ' ')
        grid = [[cell(x) for x in r.find_all(['th', 'td'])] for r in rows]
        w = max(len(r) for r in grid)
        grid = [r + [''] * (w - len(r)) for r in grid]
        if rows[0].find('th'): head, body = grid[0], grid[1:]
        else: head, body = [' '] * w, grid
        s = '| ' + ' | '.join(head) + ' |\n|' + '---|' * w + '\n'
        s += ''.join('| ' + ' | '.join(r) + ' |\n' for r in body)
        return s

    def quiz(self, q):
        out = []
        ask = q.find(class_='ask')
        out.append('**Quiz:** ' + (self.para(ask) if ask else ''))
        for pre in q.find_all('pre'):
            out.append(fence(pre).rstrip('\n'))
        opts = []; right = None
        for inp in q.find_all('input'):
            lab = q.find('label', attrs={'for': inp.get('id')})
            txt = self.para(lab) if lab else ''
            letter = chr(ord('A') + len(opts))
            opts.append(f"- **{letter}.** {txt}")
            if 'r' in (inp.get('class') or []): right = (letter, txt)
        out.append('\n'.join(opts))
        yes = q.find('p', class_='yes') or q.find(class_='yes')
        expl = self.para(yes) if yes else ''
        ans = f"**{right[0]}.** {right[1]}" if right else ''
        out.append(f"<details>\n<summary>Answer</summary>\n\n{ans}\n\n{expl}\n\n</details>")
        # other paragraphs in quiz that are not ask/fb
        return '\n\n'.join(out) + '\n'

def convert(stem, d):
    soup = BeautifulSoup(open(os.path.join(RAW, stem + '.html'), encoding='utf-8').read(), 'html.parser')
    body = soup.body
    out = []
    Conv(d).blocks(body, out)
    md = '\n'.join(s.rstrip() + '\n' for s in out if s.strip())
    md = re.sub(r'\n{3,}', '\n\n', md)
    return md

if __name__ == '__main__':
    for i, stem, d in PAGES:
        os.makedirs(os.path.join(REPO, d), exist_ok=True)
        md = convert(stem, d)
        open(os.path.join(REPO, d, 'README.md'), 'w').write(md)
        print(d, len(md))
