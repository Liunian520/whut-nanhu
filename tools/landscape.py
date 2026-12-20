"""Refresh the local map layers and in-game views after --survey ... --landscape."""
import csv
import json
from pathlib import Path
import shutil
import sys


def refresh(source):
    output = Path(__file__).resolve().parents[1] / '校正报告/views/landscape'
    output.mkdir(parents=True, exist_ok=True)
    templates = Path(__file__).resolve().parent / 'report'
    if not (output.parents[1] / '绿植与步道.html').exists():
        shutil.copy2(templates / 'landscape.html', output.parents[1] / '绿植与步道.html')
    if not (output / 'view.js').exists():
        shutil.copy2(templates / 'view.js', output / 'view.js')
    layers = {}
    for name in ('roads', 'verges', 'trees', 'beds'):
        path = source / (name + '.csv')
        with path.open(encoding='utf-8') as file:
            rows = csv.reader(file)
            next(rows)
            layers[name] = [
                [row[0], *map(float, row[1:])] if name == 'roads' else list(map(float, row))
                for row in rows
            ]
        if path.resolve().parent != output:
            shutil.copy2(path, output)
    if source.resolve() != output:
        for image in source.glob('*.png'):
            shutil.copy2(image, output)
    data = json.dumps(layers, separators=(',', ':'), allow_nan=False)
    (output / 'map.js').write_text('const ground = ' + data + ';\n', encoding='utf-8')


if __name__ == '__main__':
    refresh(Path(sys.argv[1]))
