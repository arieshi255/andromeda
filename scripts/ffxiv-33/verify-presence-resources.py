#!/usr/bin/env python3
"""Independent EXH/EXDF witnesses for the exact 3.3 Richpresence recovery."""
import hashlib
import json
from pathlib import Path
import struct
import sys


def require(value, message):
    if not value:
        raise ValueError(message)


def span(data, offset, length):
    require(0 <= offset <= len(data) and 0 <= length <= len(data) - offset, 'truncated resource')
    return data[offset:offset + length]


def number(data, offset, width):
    return int.from_bytes(span(data, offset, width), 'big')


class Sheet:
    def __init__(self, root, name, page, size, columns):
        self.name = name
        self.size = size
        header = (root / f'{name}.exh').read_bytes()
        self.data = (root / f'{name}_{page}.exd').read_bytes()
        require(header[:4] == b'EXHF' and self.data[:4] == b'EXDF', 'invalid magic')
        require(number(header, 6, 2) == size and number(header, 8, 2) == columns, 'header shape changed')
        require(number(header, 16, 2) == 1, 'ordinary rows required')
        self.columns = [struct.unpack('>HH', span(header, 32 + i * 4, 4)) for i in range(columns)]
        index_size = number(self.data, 8, 4)
        require(index_size % 8 == 0, 'invalid index size')
        index = span(self.data, 32, index_size)
        self.index_end = 32 + index_size
        self.rows = dict(struct.iter_unpack('>II', index))
        require(len(self.rows) * 8 == index_size, 'duplicate row ID')

    def field(self, row, ordinal, kind, offset):
        require(self.columns[ordinal] == (kind, offset), f'{self.name}: field contract changed')
        start = self.rows[row]
        require(start >= self.index_end, 'row overlaps index')
        require(number(self.data, start + 4, 2) == 1, 'unexpected subrow count')
        body = span(self.data, start + 6, number(self.data, start, 4))
        fixed = span(body, 0, self.size)
        width = {0: 4, 1: 1, 3: 1, 5: 2}[kind]
        value = number(fixed, offset, width)
        if kind != 0:
            return value
        at = self.size + value
        require(at < len(body), 'string outside row')
        end = body.find(b'\0', at)
        require(end >= at, 'unterminated string')
        return body[at:end].decode('utf-8', errors='strict')


def main():
    root, conditions = (Path(p).resolve(strict=True) for p in sys.argv[1:])
    territory = Sheet(root, 'TerritoryType', '1', 56, 29)
    places = Sheet(root, 'PlaceName', '0_en', 24, 10)
    jobs = Sheet(root, 'ClassJob', '0_en', 96, 43)
    statuses = Sheet(root, 'OnlineStatus', '0_en', 12, 4)
    worlds = Sheet(root, 'World', '0', 8, 4)
    centers = Sheet(root, 'WorldDCGroupType', '0', 4, 1)
    log_pages = list(conditions.glob('LogMessage_*_en.exd'))
    require(len(log_pages) == 1, 'one captured LogMessage page required')
    page = log_pages[0].stem.removeprefix('LogMessage_')
    logs = Sheet(conditions, 'LogMessage', page, 12, 5)
    permissions = Sheet(conditions, 'Permission', '0', 80, 80)
    observations = []
    for row, place, label, map_id in [(132, 52, 'New Gridania', 2), (418, 2300, 'Foundation', 218)]:
        require(territory.field(row, 5, 5, 32) == place, 'PlaceName join changed')
        require(places.field(place, 0, 0, 0) == label, 'place name changed')
        require(territory.field(row, 6, 5, 34) == map_id, 'map join changed')
        observations.append({'territory': row, 'place': place, 'name': label, 'map': map_id})
    for row, name, dc, dc_name in [(23, 'Asura', 3, 'Mana'), (67, 'Shiva', 6, 'Chaos')]:
        require(worlds.field(row, 0, 0, 0) == name, 'world name changed')
        require(worlds.field(row, 2, 3, 5) == dc, 'DC join changed')
        require(centers.field(dc, 0, 0, 0) == dc_name, 'DC name changed')
        observations.append({'world': row, 'name': name, 'dc': dc, 'dcName': dc_name})
    require(jobs.field(19, 0, 0, 0) == 'paladin', 'job name changed')
    require(jobs.field(19, 1, 0, 4) == 'PLD', 'job abbreviation changed')
    require(statuses.field(0, 2, 0, 0) == '', 'offline label changed')
    require(statuses.field(17, 2, 0, 0) == 'Away from Keyboard', 'AFK label changed')
    # 0x1405011E0 indexes LogMessage[4500 + failing condition]. The two byte
    # arrays in its predicate are independently bounded to 80 by 0x140501090.
    for ordinal, reason in [(26, 'bound by duty'), (27, 'occupied'), (35, 'fishing'),
                            (50, 'watching a cutscene'), (70, 'watching a cutscene')]:
        text = logs.field(4500 + ordinal, 4, 0, 0)
        require(text == f'Unable to execute command while {reason}.', 'condition semantic witness changed')
        require(permissions.columns[ordinal] == (1, ordinal), 'permission byte mapping changed')
        observations.append({'condition': ordinal, 'logRow': 4500 + ordinal, 'text': text})
    names = {line.split(',')[0] for line in (root / 'root.exl').read_text().splitlines()[1:]}
    require('TerritoryType' in names and 'World' in names, 'invalid root sheet inventory')
    require('LoadingImage' not in names, 'LoadingImage sheet exists: investigate its joins')
    print(json.dumps({
        'passed': True,
        'scope': 'exact captured archive semantics; no live-memory or native-call claim',
        'resources': {str(p): hashlib.sha256(p.read_bytes()).hexdigest()
                      for folder in [root, conditions] for p in sorted(folder.iterdir()) if p.is_file()},
        'observations': observations,
        'loadingImage': {'listedInRoot': False, 'territoryColumns': len(territory.columns)},
        'bodyMarker': 'RICH_PRESENCE_RESOURCE_WITNESS_DONE'
    }, indent=2))


if __name__ == '__main__':
    main()
