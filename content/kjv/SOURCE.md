# Where the built-in KJV comes from

`kjv.tsv` is the King James Version (Authorized Version, 1769 Oxford standard text) as distributed by the CrossWire Bible Society.

| | |
| --- | --- |
| Original source | CrossWire Bible Society, KJV module: https://gitlab.com/crosswire-bible-society/kjv |
| Copy we converted | npm package `@metaxia/scriptures-source-crosswire-kjv`, version 2.1.0 (a JSON conversion of the CrossWire module) |
| Verses | 31,102 (Genesis 1:1 to Revelation 22:21, no gaps) |
| Made by | `tools/kjv/build-kjv.mjs` |
| Converted on | 2026-12-12 |

## Copyright status

- The KJV text is in the **public domain** everywhere except the United Kingdom.
- In the United Kingdom the King James Version is under **Crown copyright** (letters patent held by Cambridge University Press). CrossWire distributes its module under a "general public license for distribution for any purpose". A church in the UK that wants certainty should check the Crown's terms before shipping the app there.
- The npm package's own code is MIT licensed. We use only its data.

## Changes made during conversion

- **Divine name in capitals.** The JSON conversion lost CrossWire's markup for the small-capitals divine name, so "LORD" and "GOD" came out as "Lord" and "God". The script restores them: a word tagged with Strong's H3068 or H3069 (the Hebrew name YHWH) or H3050 (Jah) is written in capitals, as printed KJV Bibles do. Result: LORD 6,556 times, GOD 310, JEHOVAH 5, JAH 1. "Lord" for the Hebrew *Adonai* stays as it is.
- **Brackets.** Spaces inside square brackets are tidied (`[ but ]` becomes `[but]`). The brackets mark words the translators added, and are kept as in the source.
- Nothing else is changed: no words, spelling or punctuation.

## How to regenerate

From the repository root:

```sh
mkdir -p /tmp/kjv && (cd /tmp/kjv && npm pack @metaxia/scriptures-source-crosswire-kjv@2.1.0 && tar xzf metaxia-scriptures-source-crosswire-kjv-2.1.0.tgz)
node tools/kjv/build-kjv.mjs /tmp/kjv/package/data/crosswire-KJV
cargo test -p remnant-core bible
```

The script checks that it wrote exactly 31,102 verses.

## Red letters (the words of Jesus)

`kjv-red.tsv` says which words of each verse Jesus spoke, for the red letters option in Settings. Each line is `book`, `chapter`, `verse` and the word ranges, counted from 0 after splitting the verse at spaces (`0-9,15` means words 0 to 9 and word 15).

| | |
| --- | --- |
| Source | CrossWire's own KJV module source, `kjv.osis.xml` (module version 3.1), from https://gitlab.com/crosswire-bible-society/kjv |
| Marking used | `<q who="Jesus">` (CrossWire's red letter markup, `OSISRedLetterWords`) |
| Verses with red words | 2,026 (41,507 words) |
| Made by | `tools/kjv/build-red-letters.mjs` |
| Made on | 2026-12-13 |
| License | The module's `kjv.conf` gives `DistributionLicense=GPL`. Only the positions of words are taken, not the module's text or code. |

The script lines the module's letters up with `kjv.tsv` letter by letter (it stops if any letter differs), and counts a word as red when most of its letters are inside Jesus' words. To make it again:

```sh
mkdir -p /tmp/kjvosis && curl -sL -o /tmp/kjvosis/kjv.osis.xml 'https://gitlab.com/api/v4/projects/crosswire-bible-society%2Fkjv/repository/files/kjv.osis.xml/raw?ref=HEAD'
node tools/kjv/build-red-letters.mjs /tmp/kjvosis/kjv.osis.xml
cargo test -p remnant-core red
```
