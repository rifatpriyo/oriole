import { describe, expect, it } from 'vitest';
import { parseReleaseNotes, plainText } from './releaseNotes';

describe('plainText', () => {
  it('keeps the words and drops the Markdown', () => {
    expect(plainText('**Find in page** with `Ctrl+F` and _care_')).toBe('Find in page with Ctrl+F and care');
    expect(plainText('See [the guide](https://example.com/a_b) for #123')).toBe('See the guide for #123');
    expect(plainText('![shot](a.png) Fixed <b>bold</b><br> text')).toBe('Fixed bold text');
  });

  it('leaves names with underscores and code alone', () => {
    expect(plainText('rename my_file_name')).toBe('rename my_file_name');
    expect(plainText('use `<main>` and `a*b*c`')).toBe('use <main> and a*b*c');
    expect(plainText('3 < 4 and 5 > 2')).toBe('3 < 4 and 5 > 2');
  });
});

describe('parseReleaseNotes', () => {
  it('groups a changelog section, whatever order it is written in', () => {
    const notes = parseReleaseNotes(
      ['A calmer oriole.', '', '### Fixed', '- One', '### Added', '- Two', '* Three', '### Changed', '1. Four'].join('\n'),
    );
    expect(notes).toEqual({
      summary: 'A calmer oriole.',
      sections: [
        { kind: 'added', title: 'New', items: ['Two', 'Three'] },
        { kind: 'improved', title: 'Improved', items: ['Four'] },
        { kind: 'fixed', title: 'Fixed', items: ['One'] },
      ],
    });
  });

  it('takes other names for the same headings, and keeps the rest as written', () => {
    const notes = parseReleaseNotes('### FEATURES\n- a\n### New\n- b\n### Bug fixes\n- c\n### Known issues\n- d');
    expect(notes.sections).toEqual([
      { kind: 'added', title: 'New', items: ['a', 'b'] },
      { kind: 'fixed', title: 'Fixed', items: ['c'] },
      { kind: 'other', title: 'Known issues', items: ['d'] },
    ]);
  });

  it('reads a plain paragraph as the summary', () => {
    expect(parseReleaseNotes('Find in page,\nand a history.')).toEqual({ summary: 'Find in page, and a history.', sections: [] });
  });

  it('reads a bare list as one group without a heading', () => {
    expect(parseReleaseNotes('- a\n- b')).toEqual({ summary: null, sections: [{ kind: 'other', title: '', items: ['a', 'b'] }] });
  });

  it('joins continued lines and nested lists to their item', () => {
    const notes = parseReleaseNotes('### Added\n- Find in page\n  with a count\n  - and options\n- History\nthat is never saved');
    expect(notes.sections[0].items).toEqual(['Find in page with a count and options', 'History that is never saved']);
  });

  it('reads the tables of the older changelog sections', () => {
    const notes = parseReleaseNotes(
      [
        '**2026-12-14** · Find in page.', '', "### What you'll notice", '',
        '| Where | What changed |', '| --- | --- |', '| **Find in page** | Press Ctrl+F. |', '',
        '### Under the hood', '', '- Native find', '', '---',
      ].join('\n'),
    );
    expect(notes).toEqual({
      summary: 'Find in page.',
      sections: [
        { kind: 'other', title: "What you'll notice", items: ['Find in page: Press Ctrl+F.'] },
        { kind: 'other', title: 'Under the hood', items: ['Native find'] },
      ],
    });
  });

  it('handles Windows line endings and nothing at all', () => {
    expect(parseReleaseNotes('### Fixed\r\n- a\r\n\r\n- b\r\n').sections).toEqual([{ kind: 'fixed', title: 'Fixed', items: ['a', 'b'] }]);
    for (const empty of ['', '  \n', null, undefined]) {
      expect(parseReleaseNotes(empty)).toEqual({ summary: null, sections: [] });
    }
  });
});
