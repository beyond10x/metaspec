import type {ReactNode} from 'react';
import type {PageLinksData, Presentation} from './types.js';

/**
 * Links to pages outside the pack, as the manifest names them (D327): each a plain anchor with its
 * href as given and rel="noopener", its title drawn as text. The build already put the pack's
 * route base before a relative href (D376); the component reads no route of its own.
 */
export function PageLinks({data}: {data: PageLinksData; presentation?: Presentation}): ReactNode {
  return (
    <ul className="sa-links">
      {data.links.map((l, i) => (
        <li key={i}>
          <a href={l.href} rel="noopener">
            {l.title}
          </a>
        </li>
      ))}
    </ul>
  );
}
