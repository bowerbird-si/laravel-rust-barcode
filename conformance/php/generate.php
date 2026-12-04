<?php

declare(strict_types=1);

/**
 * Generates conformance/fixtures from the pinned milon/barcode Composer package.
 *
 * Calls only the public PHP API of DNS1D and DNS2D (plus the facade-documented *Uri helpers, through a
 * minimal deterministic public_path()/url() shim) and records what it returns: strings, decoded raster
 * facts, written paths, and thrown exceptions. It never reflects on the package or reads its internal
 * data structures.
 *
 * Raster notes: compressed PNG/JPEG bytes are not recorded, because a native encoder cannot reproduce
 * libgd/libjpeg byte for byte. A 1D "scanline" is the sequence of [dark (0|1), width in px] runs along one
 * image row. Rows that cross the human-readable text are font-dependent: `hri_band` names them so a port
 * with another bitmap font can leave them out of its comparison.
 */

$GLOBALS['__conformance_public_root'] = rtrim(sys_get_temp_dir(), DIRECTORY_SEPARATOR)
    . DIRECTORY_SEPARATOR
    . 'laravel-rust-barcode-conformance-public';

/** Height in pixels of the built-in bitmap font the PHP package draws the code text with. */
const HRI_FONT_HEIGHT = 13;

if (!function_exists('public_path')) {
    function public_path(string $path = ''): string
    {
        $root = $GLOBALS['__conformance_public_root'];
        $trimmed = ltrim($path, '/\\');
        if ($trimmed === '') {
            return $root;
        }
        return $root . DIRECTORY_SEPARATOR . $trimmed;
    }
}

if (!function_exists('url')) {
    function url(string $path = ''): string
    {
        return 'https://example.test/' . ltrim(str_replace('\\', '/', $path), '/');
    }
}

require __DIR__ . '/vendor/autoload.php';

use Milon\Barcode\DNS1D;
use Milon\Barcode\DNS2D;

ini_set('precision', '14');
date_default_timezone_set('UTC');
setlocale(LC_ALL, 'C');

$publicRoot = $GLOBALS['__conformance_public_root'];
$storeDir = $publicRoot . DIRECTORY_SEPARATOR . 'barcodes';
if (!is_dir($storeDir)) {
    mkdir($storeDir, 0755, true);
}

// A 24x24 geometric logo authored here for the compositing cases: a blue square with a white cross.
$logoPath = $publicRoot . DIRECTORY_SEPARATOR . 'synthetic-logo.png';
$logoImg = imagecreatetruecolor(24, 24);
$logoBlue = imagecolorallocate($logoImg, 24, 96, 200);
$logoWhite = imagecolorallocate($logoImg, 255, 255, 255);
imagefilledrectangle($logoImg, 0, 0, 23, 23, $logoBlue);
imagefilledrectangle($logoImg, 10, 4, 13, 19, $logoWhite);
imagefilledrectangle($logoImg, 4, 10, 19, 13, $logoWhite);
imagepng($logoImg, $logoPath);

register_shutdown_function(static function () use ($publicRoot): void {
    if (!is_dir($publicRoot)) {
        return;
    }
    $it = new RecursiveIteratorIterator(
        new RecursiveDirectoryIterator($publicRoot, FilesystemIterator::SKIP_DOTS),
        RecursiveIteratorIterator::CHILD_FIRST
    );
    foreach ($it as $item) {
        if ($item->isDir()) {
            @rmdir($item->getPathname());
        } else {
            @unlink($item->getPathname());
        }
    }
    @rmdir($publicRoot);
});

/**
 * One pixel as [r, g, b, a], with a from 0 (clear) to 255 (opaque).
 *
 * @return array{0:int,1:int,2:int,3:int}
 */
function pixelRgba(GdImage $img, int $x, int $y): array
{
    $c = imagecolorsforindex($img, imagecolorat($img, $x, $y));
    // GD stores alpha as 0 (opaque) .. 127 (clear).
    return [$c['red'], $c['green'], $c['blue'], (int) round((127 - $c['alpha']) * 255 / 127)];
}

/**
 * A pixel is part of a bar or module when it is opaque and close to the requested foreground colour.
 * The test is against the foreground, not against a corner pixel: without padding the corner pixel is a
 * bar. The tolerance absorbs JPEG ringing at bar edges.
 *
 * @param array{0:int,1:int,2:int,3:int} $px
 * @param array{0:int,1:int,2:int} $fg
 */
function isBarPixel(array $px, array $fg): bool
{
    if ($px[3] < 128) {
        return false;
    }
    $diff = max(abs($px[0] - $fg[0]), abs($px[1] - $fg[1]), abs($px[2] - $fg[2]));
    return $diff <= 40;
}

/**
 * The [bar (0|1), width in px] runs along image row $y.
 *
 * @param array{0:int,1:int,2:int} $fg
 * @return list<array{0:int,1:int}>
 */
function scanlineRuns(GdImage $img, int $width, int $y, array $fg): array
{
    $runs = [];
    $cur = null;
    $len = 0;
    for ($x = 0; $x < $width; ++$x) {
        $bar = isBarPixel(pixelRgba($img, $x, $y), $fg) ? 1 : 0;
        if ($cur === null) {
            $cur = $bar;
            $len = 1;
        } elseif ($bar === $cur) {
            ++$len;
        } else {
            $runs[] = [$cur, $len];
            $cur = $bar;
            $len = 1;
        }
    }
    if ($cur !== null) {
        $runs[] = [$cur, $len];
    }
    return $runs;
}

/**
 * Whether the PHP package draws the human-readable code for this case: SVG and HTML take `showCode` as
 * given, while PNG and JPG draw it only on the methods that accept it (the *Uri helpers never do).
 *
 * @param array<string,mixed> $case
 */
function caseDrawsCode(array $case): bool
{
    $withText = ['getBarcodeSVG', 'getBarcodeHTML', 'getBarcodePNG', 'getBarcodeJPG', 'getBarcodePNGPath', 'getBarcodeJPGPath'];
    return in_array($case['method'], $withText, true) && (bool) ($case['input']['showCode'] ?? false);
}

/**
 * The observable facts of a decoded PNG or JPEG.
 *
 * @param array<string,mixed> $case
 * @return array<string,mixed>
 */
function inspectRaster(string $bytes, string $mime, array $case): array
{
    $img = @imagecreatefromstring($bytes);
    if ($img === false) {
        throw new RuntimeException('Failed to decode the image generated for case ' . $case['id']);
    }

    $width = imagesx($img);
    $height = imagesy($img);

    $input = $case['input'];
    $fgColor = array_map('intval', $input['color'] ?? [0, 0, 0]);
    $fg = [$fgColor[0], $fgColor[1], $fgColor[2]];

    $barCount = 0;
    $minX = $width;
    $minY = $height;
    $maxX = -1;
    $maxY = -1;
    $barRgba = null;
    $backgroundRgba = null;
    $clearPixels = 0;

    for ($y = 0; $y < $height; ++$y) {
        for ($x = 0; $x < $width; ++$x) {
            $px = pixelRgba($img, $x, $y);
            if ($px[3] < 16) {
                ++$clearPixels;
            }
            if (isBarPixel($px, $fg)) {
                ++$barCount;
                $barRgba ??= $px;
                $minX = min($minX, $x);
                $minY = min($minY, $y);
                $maxX = max($maxX, $x);
                $maxY = max($maxY, $y);
            } else {
                $backgroundRgba ??= $px;
            }
        }
    }

    $facts = [
        'mime' => $mime,
        'width' => $width,
        'height' => $height,
        'transparent' => $clearPixels > 0,
        'clear_pixel_count' => $clearPixels,
        'background_rgba' => $backgroundRgba,
        'bar_rgba' => $barRgba,
        'bar_pixel_count' => $barCount,
        'bar_bbox' => $barCount > 0 ? [$minX, $minY, $maxX, $maxY] : null,
    ];

    $pad = max(0, (int) ($input['padding'] ?? 0));

    if ($case['surface'] === '1d') {
        $h = (float) ($input['h'] ?? 30);
        $hriBand = null;
        if (caseDrawsCode($case)) {
            // The text sits in the last 13 rows and the bars stop above it.
            $hriBand = [$pad + (int) $h - HRI_FONT_HEIGHT, $pad + (int) $h - 1];
        }
        // First row below the bars: every scanline is taken inside the bars, never in the text.
        $belowBars = $pad + (int) $h - ($hriBand === null ? 0 : HRI_FONT_HEIGHT);
        $clamp = static fn (int $y): int => max(0, min($height - 1, min($y, $belowBars - 1)));
        $yTop = $clamp($pad + (int) floor($h * 0.15));
        $yMid = $clamp($pad + (int) floor($h * 0.50));
        $yLow = $clamp($pad + (int) floor($h * 0.85));
        $facts['hri_band'] = $hriBand;
        $facts['scanlines'] = [
            'top' => ['y' => $yTop, 'runs' => scanlineRuns($img, $width, $yTop, $fg)],
            'mid' => ['y' => $yMid, 'runs' => scanlineRuns($img, $width, $yMid, $fg)],
            'low' => ['y' => $yLow, 'runs' => scanlineRuns($img, $width, $yLow, $fg)],
        ];
        return $facts;
    }

    $mw = (int) ($input['w'] ?? 3);
    $mh = (int) ($input['h'] ?? 3);
    if (!empty($input['logo'])) {
        // The logo covers the modules, so record its box instead of the grid.
        $frac = max(0.05, min(0.35, (float) ($input['logo_width_percent'] ?? 0.2)));
        $targetW = (int) max(1, round($width * $frac));
        $logoPad = (int) max(2, round($targetW * 0.12));
        $boxW = $targetW + (2 * $logoPad);
        $left = (int) (($width - $boxW) / 2);
        $cy = intdiv($height, 2);
        $facts['logo_box'] = [
            'left' => $left,
            'top' => (int) (($height - $boxW) / 2),
            'width' => $boxW,
            'center_rgba' => pixelRgba($img, intdiv($width, 2), $cy),
            // One pixel inside the box's left edge: the white padding behind the logo.
            'padding_rgba' => pixelRgba($img, max(0, $left + 1), $cy),
            // One pixel outside the box's left edge, on the module grid's centre row.
            'outside_rgba' => pixelRgba($img, max(0, $left - 2), $cy),
        ];
        return $facts;
    }

    if ($mw <= 0 || $mh <= 0) {
        return $facts;
    }
    // One sample per module, at its centre: the rendered grid, read back from the image.
    $cols = intdiv($width - 2 * $pad, $mw);
    $rows = intdiv($height - 2 * $pad, $mh);
    $grid = [];
    for ($r = 0; $r < $rows; ++$r) {
        $cy = $pad + ($r * $mh) + intdiv($mh, 2);
        $line = '';
        for ($c = 0; $c < $cols; ++$c) {
            $cx = $pad + ($c * $mw) + intdiv($mw, 2);
            $line .= isBarPixel(pixelRgba($img, $cx, $cy), $fg) ? '#' : '.';
        }
        $grid[] = $line;
    }
    $facts['module_rows'] = $rows;
    $facts['module_cols'] = $cols;
    $facts['module_grid'] = $grid;
    return $facts;
}

function decodePayload(array $input): string
{
    if (isset($input['code_hex'])) {
        $bin = hex2bin($input['code_hex']);
        if ($bin === false) {
            throw new RuntimeException('Invalid code_hex: ' . $input['code_hex']);
        }
        return $bin;
    }
    return (string) ($input['code'] ?? '');
}

function decodeType(array $input): string
{
    if (isset($input['type_hex'])) {
        $bin = hex2bin($input['type_hex']);
        if ($bin === false) {
            throw new RuntimeException('Invalid type_hex: ' . $input['type_hex']);
        }
        return $bin;
    }
    return (string) ($input['type'] ?? '');
}

/**
 * Read the file a *Path or *Uri case wrote, delete it, and return its raster facts.
 *
 * @param array<string,mixed> $case
 * @return array<string,mixed>
 */
function inspectWrittenFile(string $relative, string $mime, array $case, string $publicRoot): array
{
    $abs = $publicRoot . DIRECTORY_SEPARATOR . ltrim(str_replace('\\', '/', $relative), '/');
    if (!is_file($abs)) {
        throw new RuntimeException('No file was written for case ' . $case['id'] . ': ' . $abs);
    }
    $bytes = file_get_contents($abs);
    @unlink($abs);
    return inspectRaster((string) $bytes, $mime, $case);
}

/**
 * The exact module grid of a 2D symbol, read from the SVG PHP renders for it at one pixel per module and
 * without padding: one rectangle per dark module, at integer module coordinates.
 *
 * `rows_hex` bit-packs each row from its leftmost column, most significant bit first, zero-padded to whole
 * nibbles. It is the compact reference grid for a port whose encoder may choose another valid symbol.
 *
 * @param array<string,mixed> $case
 * @return array{cols:int,rows:int,rows_hex:list<string>,dark_modules:int}
 */
function gridFromSvg(array $case, string $code, string $type): array
{
    $gen = new DNS2D();
    if (array_key_exists('seed', $case['input'])) {
        mt_srand((int) $case['input']['seed']);
    }
    $svg = $gen->getBarcodeSVG($code, $type, 1, 1, 'black');
    if (!preg_match('/^<svg width="(\d+)" height="(\d+)"/m', $svg, $size)) {
        throw new RuntimeException('Could not read the SVG size for the grid of case ' . $case['id']);
    }
    $cols = (int) $size[1];
    $rows = (int) $size[2];
    if ($cols < 1 || $rows < 1) {
        throw new RuntimeException('Empty symbol for case ' . $case['id']);
    }
    $dark = array_fill(0, $rows, str_repeat('0', $cols));
    preg_match_all('/<rect x="(\d+)" y="(\d+)"/', $svg, $cells, PREG_SET_ORDER);
    foreach ($cells as $cell) {
        $x = (int) $cell[1];
        $y = (int) $cell[2];
        if ($x >= $cols || $y >= $rows) {
            throw new RuntimeException('A dark module falls outside the symbol of case ' . $case['id']);
        }
        $dark[$y][$x] = '1';
    }
    $hex = [];
    foreach ($dark as $line) {
        $packed = '';
        foreach (str_split($line) as $i => $bit) {
            if ($i % 8 === 0) {
                $packed .= "\0";
            }
            if ($bit === '1') {
                $packed[strlen($packed) - 1] = chr(ord($packed[strlen($packed) - 1]) | (1 << (7 - ($i % 8))));
            }
        }
        $hex[] = bin2hex($packed);
    }
    return [
        'cols' => $cols,
        'rows' => $rows,
        'rows_hex' => $hex,
        'dark_modules' => count($cells),
    ];
}

/**
 * Run one case against the public PHP API and return the fixture record.
 *
 * @param array<string,mixed> $case
 * @return array<string,mixed>
 */
function runCase(array $case, string $storeDir, string $publicRoot, string $logoPath): array
{
    $surface = $case['surface'];
    $method = $case['method'];
    $input = $case['input'];
    $expectError = (bool) ($case['expect_error'] ?? false);
    $code = decodePayload($input);
    $type = decodeType($input);

    $gen = $surface === '1d' ? new DNS1D() : new DNS2D();
    $gen->setStorPath($storeDir);
    if (array_key_exists('padding', $input)) {
        $gen->setPadding((int) $input['padding']);
    }
    if ($surface === '2d' && !empty($input['logo'])) {
        $gen->setLogo($logoPath, (float) ($input['logo_width_percent'] ?? 0.2));
    }
    if (array_key_exists('seed', $input)) {
        // The QR encoder picks candidate masks with rand(); a seed makes the symbol reproducible.
        mt_srand((int) $input['seed']);
    }

    // Some rejected inputs make the package emit PHP notices before it throws (Code 93's checksum on an
    // unsupported control byte, for one). Collect them: a case that then *succeeds* with notices is
    // undefined behaviour and must not become a fixture.
    $notices = [];
    set_error_handler(static function (int $errno, string $errstr) use (&$notices): bool {
        $notices[] = $errstr;
        return true;
    });

    try {
        if ($surface === '1d') {
            $res = match ($method) {
                'getBarcodeSVG' => $gen->getBarcodeSVG(
                    $code,
                    $type,
                    $input['w'] ?? 2,
                    $input['h'] ?? 30,
                    $input['color'] ?? 'black',
                    $input['showCode'] ?? true,
                    $input['inline'] ?? false
                ),
                'getBarcodeHTML' => $gen->getBarcodeHTML(
                    $code,
                    $type,
                    $input['w'] ?? 2,
                    $input['h'] ?? 30,
                    $input['color'] ?? 'black',
                    $input['showCode'] ?? 0
                ),
                'getBarcodePNG' => $gen->getBarcodePNG(
                    $code,
                    $type,
                    $input['w'] ?? 2,
                    $input['h'] ?? 30,
                    $input['color'] ?? [0, 0, 0],
                    $input['showCode'] ?? false,
                    $input['bgcolor'] ?? null
                ),
                'getBarcodeJPG' => $gen->getBarcodeJPG(
                    $code,
                    $type,
                    $input['w'] ?? 2,
                    $input['h'] ?? 30,
                    $input['color'] ?? [0, 0, 0],
                    $input['showCode'] ?? false
                ),
                'getBarcodePNGPath', 'getBarcodeJPGPath' => $method === 'getBarcodePNGPath'
                    ? $gen->getBarcodePNGPath(
                        $code,
                        $type,
                        $input['w'] ?? 2,
                        $input['h'] ?? 30,
                        $input['color'] ?? [0, 0, 0],
                        $input['showCode'] ?? false,
                        $input['bgcolor'] ?? null,
                        $input['filename'] ?? null
                    )
                    : $gen->getBarcodeJPGPath(
                        $code,
                        $type,
                        $input['w'] ?? 2,
                        $input['h'] ?? 30,
                        $input['color'] ?? [0, 0, 0],
                        $input['showCode'] ?? false,
                        $input['filename'] ?? null
                    ),
                'getBarcodePNGUri' => $gen->getBarcodePNGUri(
                    $code,
                    $type,
                    $input['w'] ?? 2,
                    $input['h'] ?? 30,
                    $input['color'] ?? [0, 0, 0]
                ),
                'getBarcodeJPGUri' => $gen->getBarcodeJPGUri(
                    $code,
                    $type,
                    $input['w'] ?? 2,
                    $input['h'] ?? 30,
                    $input['color'] ?? [0, 0, 0]
                ),
                default => throw new RuntimeException('Unsupported 1D method: ' . $method),
            };
        } else {
            $res = match ($method) {
                'getBarcodeSVG' => $gen->getBarcodeSVG(
                    $code,
                    $type,
                    $input['w'] ?? 3,
                    $input['h'] ?? 3,
                    $input['color'] ?? 'black'
                ),
                'getBarcodeHTML' => $gen->getBarcodeHTML(
                    $code,
                    $type,
                    $input['w'] ?? 10,
                    $input['h'] ?? 10,
                    $input['color'] ?? 'black'
                ),
                'getBarcodePNG' => $gen->getBarcodePNG(
                    $code,
                    $type,
                    $input['w'] ?? 3,
                    $input['h'] ?? 3,
                    $input['color'] ?? [0, 0, 0],
                    $input['bgcolor'] ?? null
                ),
                'getBarcodePNGPath' => $gen->getBarcodePNGPath(
                    $code,
                    $type,
                    $input['w'] ?? 3,
                    $input['h'] ?? 3,
                    $input['color'] ?? [0, 0, 0],
                    $input['bgcolor'] ?? null,
                    $input['filename'] ?? null
                ),
                'getBarcodePNGUri' => $gen->getBarcodePNGUri(
                    $code,
                    $type,
                    $input['w'] ?? 3,
                    $input['h'] ?? 3,
                    $input['color'] ?? [0, 0, 0]
                ),
                default => throw new RuntimeException('Unsupported 2D method: ' . $method),
            };
        }
    } catch (Throwable $e) {
        restore_error_handler();
        if (!$expectError) {
            throw new RuntimeException(
                sprintf('Unexpected %s on case %s: %s', get_class($e), $case['id'], $e->getMessage()),
                0,
                $e
            );
        }
        return [
            'id' => $case['id'],
            'ability' => $case['ability'],
            'surface' => $surface,
            'method' => $method,
            'input' => $input,
            'expected' => [
                'error_class' => get_class($e),
                'error_message' => $e->getMessage(),
            ],
        ];
    }

    restore_error_handler();
    if ($expectError) {
        throw new RuntimeException('Expected an error for case ' . $case['id'] . ', but PHP succeeded');
    }
    if ($notices !== []) {
        throw new RuntimeException(
            sprintf('Case %s succeeded but PHP emitted notices: %s', $case['id'], implode(' | ', $notices))
        );
    }

    $expected = match ($method) {
        'getBarcodeSVG', 'getBarcodeHTML' => ['output' => (string) $res],
        'getBarcodePNG' => inspectRaster(base64_decode((string) $res, true), 'image/png', $case),
        'getBarcodeJPG' => inspectRaster(base64_decode((string) $res, true), 'image/jpeg', $case),
        'getBarcodePNGPath', 'getBarcodeJPGPath' => [
            'path' => str_replace('\\', '/', (string) $res),
            'image' => inspectWrittenFile((string) $res, $method === 'getBarcodePNGPath' ? 'image/png' : 'image/jpeg', $case, $publicRoot),
        ],
        'getBarcodePNGUri', 'getBarcodeJPGUri' => (static function () use ($res, $method, $case, $publicRoot): array {
            $uri = (string) $res;
            $prefix = 'https://example.test/';
            if (!str_starts_with($uri, $prefix)) {
                throw new RuntimeException('Unexpected URI for case ' . $case['id'] . ': ' . $uri);
            }
            return [
                'uri' => $uri,
                'image' => inspectWrittenFile(substr($uri, strlen($prefix)), $method === 'getBarcodePNGUri' ? 'image/png' : 'image/jpeg', $case, $publicRoot),
            ];
        })(),
        default => throw new RuntimeException('Unhandled method: ' . $method),
    };

    if ($surface === '2d') {
        // The reference grid goes next to whatever else the case records.
        $expected['grid'] = gridFromSvg($case, $code, $type);
    }

    $out = [
        'id' => $case['id'],
        'ability' => $case['ability'],
        'surface' => $surface,
        'method' => $method,
        'input' => $input,
        'expected' => $expected,
    ];
    if (isset($case['notes'])) {
        $out['notes'] = $case['notes'];
    }
    return $out;
}

$casesDir = dirname(__DIR__) . '/cases';
$fixturesDir = dirname(__DIR__) . '/fixtures';
$fixturesCasesDir = $fixturesDir . '/cases';
if (!is_dir($fixturesCasesDir)) {
    if (!mkdir($fixturesCasesDir, 0755, true) && !is_dir($fixturesCasesDir)) {
        throw new RuntimeException('Could not create ' . $fixturesCasesDir);
    }
}

// Start from a clean directory so a removed or renamed case file cannot linger.
foreach (glob($fixturesCasesDir . '/*.json') ?: [] as $old) {
    unlink($old);
}

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles, SORT_STRING);

$seenIds = [];
$totalCases = 0;
$manifestFiles = [];

foreach ($caseFiles as $file) {
    $base = basename($file);
    $cases = json_decode((string) file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
    if (!is_array($cases)) {
        throw new RuntimeException('A case file must hold a JSON array: ' . $base);
    }
    $results = [];
    foreach ($cases as $case) {
        $id = $case['id'] ?? '';
        if (!is_string($id) || $id === '') {
            throw new RuntimeException('Missing case id in ' . $base);
        }
        if (isset($seenIds[$id])) {
            throw new RuntimeException('Duplicate case id: ' . $id);
        }
        $seenIds[$id] = true;
        $results[] = runCase($case, $storeDir, $publicRoot, $logoPath);
        ++$totalCases;
    }

    $json = json_encode($results, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
    if (file_put_contents($fixturesCasesDir . '/' . $base, $json . "\n") === false) {
        throw new RuntimeException('Could not write fixtures for ' . $base);
    }
    $manifestFiles[] = 'cases/' . $base;
}

// Provenance: the installed versions of every package that shapes the output.
$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, 512, JSON_THROW_ON_ERROR);
$packages = [];
foreach ($installed['packages'] ?? [] as $pkg) {
    if (in_array($pkg['name'] ?? '', ['milon/barcode', 'illuminate/support'], true)) {
        $packages[$pkg['name']] = $pkg['version'];
    }
}
ksort($packages);

$gdInfo = gd_info();
$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $packages,
    'extensions' => [
        'bcmath' => phpversion('bcmath') ?: 'loaded',
        'gd' => $gdInfo['GD Version'] ?? 'loaded',
    ],
    'case_count' => $totalCases,
    'files' => $manifestFiles,
];

$manifestJson = json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
if (file_put_contents($fixturesDir . '/manifest.json', $manifestJson . "\n") === false) {
    throw new RuntimeException('Could not write the manifest');
}

fwrite(STDOUT, sprintf("Generated %d conformance fixtures across %d files.\n", $totalCases, count($manifestFiles)));
