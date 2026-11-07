#!/usr/bin/env python3
"""Independent archive/filename joins for the recovered client loading-image path."""
import hashlib
import importlib.util
import json
from pathlib import Path
import struct
import sys


def main():
    sheet_root, texture_root, modern_witness = map(Path, sys.argv[1:])
    here = Path(__file__).resolve().parent
    spec = importlib.util.spec_from_file_location('resources', here / 'verify-presence-resources.py')
    resources = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(resources)
    manifest_path = here / 'loading-images.json'
    manifest = json.loads(manifest_path.read_text())
    modern = json.loads(modern_witness.read_text())
    assert modern['schema'] == manifest['modernNameWitness']['schema']
    assert modern['version'] == manifest['modernNameWitness']['version']
    names = {r['row_id']: r['fields']['FileName'] for r in modern['rows']}
    assert len(names) == len(manifest['images']) == 8
    textures = {}
    for image in manifest['images']:
        assert names[image['loadingImageId']] == image['fileName']
        path = texture_root / (image['fileName'] + '.tex')
        data = path.read_bytes()
        # Exact captured header: BC1 1920x1080, one depth slice and mip.
        assert struct.unpack_from('<IIHHHH', data) == (0x800000, 0x3420, 1920, 1080, 1, 1)
        assert len(data) == 80 + 1920 * 1080 // 2
        textures[str(path)] = hashlib.sha256(data).hexdigest()
    territory = resources.Sheet(sheet_root, 'TerritoryType', '1', 56, 29)
    places = resources.Sheet(sheet_root, 'PlaceName', '0_en', 24, 10)
    observations = []
    # Covers all seven non-default switch cases and Foundation's actual 3.3
    # region. The default covers every other valid region, including zero.
    for row, region, native, normalized in [
        (129, 22, 1, 2), (132, 23, 0, 3), (130, 24, 2, 4),
        (155, 25, 3, 5), (156, 26, 4, 6), (418, 25, 3, 5),
        (401, 497, 6, 7), (398, 498, 7, 8)
    ]:
        assert territory.field(row, manifest['sourceOrdinal'], 5, manifest['sourceOffset']) == region
        assert manifest['regionToNativeIndex'][str(region)] == native
        image = manifest['images'][native]
        assert image['nativeIndex'] == native and image['loadingImageId'] == normalized
        observations.append({'territory': row, 'region': region,
                             'regionName': places.field(region, 0, 0, 0),
                             'texture': 'common/graphics/texture/' + image['fileName'] + '.tex',
                             'normalizedLoadingImageId': normalized})
    assert manifest['images'][manifest['defaultNativeIndex']]['loadingImageId'] == 1
    inputs = [manifest_path, modern_witness, sheet_root / 'TerritoryType.exh',
              sheet_root / 'TerritoryType_1.exd', sheet_root / 'PlaceName.exh',
              sheet_root / 'PlaceName_0_en.exd']
    print(json.dumps({'passed': True, 'observations': observations, 'textures': textures,
                      'inputs': {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs},
                      'bodyMarker': 'LOADING_IMAGE_PATH_WITNESS_DONE',
                      'scope': 'exact archive field/asset joins and filename-based normalization; no live execution'}, indent=2))


if __name__ == '__main__':
    main()
