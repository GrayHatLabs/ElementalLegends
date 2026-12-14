"""The Rimewater Cavern: the Frostmarch's optional side dungeon (format 2, number 15).
Writes levels/side_15.json, then lints every room.

    python scripts/design_side.py

It is not one of the five lairs or the Dark Tower: it has no guardian and no relic.
Its great chest holds the Frost Ward charm (Ice attacks do half damage). As with the
lairs, the JSON file is the source of truth afterwards (editable in tools/level-editor).

Route: Snowdrift Hollow (fight -> small key) -> Hall of Icicles (freeze the stream with
ice bolts; an ice shrine stands by it) -> Moonlit Pool (small-key door; light the
crystals fire, ice, storm in order -> the east door opens) -> Glacier Gallery (slide the
two ice blocks onto the plates -> the north door opens) -> Rime Vault (big key) ->
Frost Crown (great chest).
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from lairkit import Room, lair, lint, write  # noqa: E402

LEVELS = pathlib.Path(__file__).resolve().parent.parent / 'levels'
NUMBER = 15
THEME = 13  # RIMEWATER CAVERN tileset (sprites::build_themes)


def cavern():
    entry = Room('entry', 'Frozen Mouth', (1, 2))
    entry.door('s', 'exit').door('n', 'hall').door('e', 'drifts')
    entry.pillars([(3, 3), (12, 3)])
    entry.rect(1, 9, 3, 11, '#').rect(12, 9, 14, 11, '#')
    entry.obj('tablet', 5, 3, text='Cold water bars the way on. Only ice can bridge it.')
    entry.obj('pot', 4, 8).obj('pot', 11, 8)
    entry.mob('wolf', 5, 6).mob('wolf', 10, 6)

    drifts = Room('drifts', 'Snowdrift Hollow', (2, 2))
    drifts.door('w', 'entry')
    drifts.shutter = 'combat'
    drifts.pillars([(4, 3), (11, 3), (4, 9), (11, 9)])
    drifts.mob('wolf', 6, 4).mob('wolf', 10, 8).mob('yeti', 9, 3).mob('beetle', 5, 9)
    drifts.obj('chest', 12, 6, contents='small_key')
    drifts.obj('crate', 2, 2).obj('crate', 13, 2).obj('pot', 13, 10)

    hall = Room('hall', 'Hall of Icicles', (1, 1))
    hall.door('s', 'entry').door('n', 'pool', 'small').door('w', 'gallery')
    # A frozen-over stream crosses the hall; the south bank holds an ice shrine.
    hall.rect(1, 4, 14, 5, '~')
    hall.rect(1, 4, 3, 5, '#')
    hall.obj('shrine', 3, 9, element='ice')
    hall.obj('tablet', 12, 9, text='Ice upon water makes a road.')
    hall.obj('chest', 13, 2, contents='map')
    hall.obj('pot', 2, 10).obj('pot', 13, 10)
    hall.mob('beetle', 8, 8)

    pool = Room('pool', 'Moonlit Pool', (1, 0), dark=True)
    pool.door('s', 'hall', 'small').door('e', 'crown', 'shutter')
    pool.shutter = 'crystals'
    pool.rect(5, 4, 10, 8, '~')
    pool.obj('crystal', 3, 3, element='fire', order=1)
    pool.obj('crystal', 12, 3, element='ice', order=2)
    pool.obj('crystal', 12, 9, element='storm', order=3)
    for x, el in [(3, 'fire'), (4, 'ice'), (11, 'storm')]:
        pool.obj('shrine', x, 10, element=el)
    pool.obj('tablet', 7, 10, text='Thaw, then freeze, then wake the storm: so the moon pool opens.')
    pool.mob('wraith', 7, 2).mob('wraith', 9, 10)

    gallery = Room('gallery', 'Glacier Gallery', (0, 1))
    gallery.door('e', 'hall').door('n', 'vault', 'shutter')
    gallery.shutter = 'plates'
    # Two walled ice lanes: each block can only slide onto its plate.
    gallery.rect(2, 3, 2, 9, '#').rect(4, 3, 4, 9, '#').set(3, 2, '#')
    gallery.set(3, 3, 'o')
    gallery.obj('ice_block', 3, 9)
    gallery.rect(6, 8, 12, 8, '#').rect(6, 10, 12, 10, '#').set(13, 9, '#')
    gallery.set(12, 9, 'o')
    gallery.obj('ice_block', 7, 9)
    gallery.obj('tablet', 9, 4, text='Two plates sleep under the glacier. Send the ice home.')
    gallery.obj('pot', 13, 2).obj('pot', 6, 2)
    gallery.mob('beetle', 10, 5)

    vault = Room('vault', 'Rime Vault', (0, 0))
    vault.door('s', 'gallery', 'shutter')
    vault.pillars([(4, 4), (11, 4), (4, 8), (11, 8)])
    vault.obj('chest', 8, 6, contents='big_key')
    vault.obj('chest', 3, 2, contents='gold:60')
    vault.obj('pot', 12, 2).obj('pot', 12, 10)
    vault.mob('yeti', 8, 9)

    crown = Room('crown', 'Frost Crown', (2, 0))
    crown.door('w', 'pool', 'shutter')
    crown.pillars([(4, 3), (11, 3), (4, 9), (11, 9)])
    crown.obj('big_chest', 8, 5)
    crown.obj('chest', 13, 10, contents='elixirs:2')
    crown.obj('tablet', 8, 9, text='Worn by the ice-queens of old: a ward against the cold.')
    crown.mob('wraith', 4, 6).mob('wolf', 12, 6)
    return [entry, drifts, hall, pool, gallery, vault, crown]


def main():
    rooms = cavern()
    problems = lint(rooms, extra_walk='~')  # the stream and pool freeze over
    data = lair(NUMBER, 'Rimewater Cavern', THEME, None, rooms)
    write(LEVELS / f'side_{NUMBER}.json', data)
    for p in problems:
        print('LINT', p)
    print(f'wrote levels/side_{NUMBER}.json ({len(rooms)} rooms, {len(problems)} lint problems)')


if __name__ == '__main__':
    main()
