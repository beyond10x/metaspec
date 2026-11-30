/** A style sheet imported with `?raw` is its text (vitest; esbuild.mjs for dist/element.js). */
declare module '*?raw' {
  const text: string;
  export default text;
}
