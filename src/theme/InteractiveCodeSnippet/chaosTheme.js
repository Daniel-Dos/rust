// Tema inspirado no "Chaos" do Ace, um dos temas disponíveis no Rust
// Playground. As cores foram adaptadas para o formato do prism-react-renderer,
// usado pelo editor interativo do curso.
export const chaosTheme = {
  plain: {
    color: '#E6E1DC',
    backgroundColor: '#161616',
  },
  styles: [
    {
      types: ['comment', 'prolog', 'doctype', 'cdata'],
      style: {color: '#555555', fontStyle: 'italic'},
    },
    {
      types: ['punctuation'],
      style: {color: '#E6E1DC'},
    },
    {
      types: ['namespace'],
      style: {color: '#999999'},
    },
    {
      types: ['constant', 'symbol'],
      style: {color: '#1EDAFB'},
    },
    {
      types: ['boolean', 'number'],
      style: {color: '#58C554'},
    },
    {
      types: ['string', 'char', 'attr-value', 'regex'],
      style: {color: '#58C554'},
    },
    {
      types: ['operator'],
      style: {color: '#FF308F'},
    },
    {
      types: ['keyword', 'atrule'],
      style: {color: '#00698F'},
    },
    {
      types: ['function', 'class-name', 'builtin', 'macro', 'type'],
      style: {color: '#00AEEF'},
    },
    {
      types: ['variable'],
      style: {color: '#997744'},
    },
    {
      types: ['tag', 'attribute'],
      style: {color: '#BE53E6'},
    },
    {
      types: ['attr-name'],
      style: {color: '#FFFF89'},
    },
    {
      types: ['property'],
      style: {color: '#1EDAFB'},
    },
    {
      types: ['deleted'],
      style: {color: '#FFFFFF', backgroundColor: '#990000'},
    },
    {
      types: ['inserted'],
      style: {color: '#8DFF0A'},
    },
    {
      types: ['important'],
      style: {color: '#FDC251', fontWeight: 'bold'},
    },
  ],
};
