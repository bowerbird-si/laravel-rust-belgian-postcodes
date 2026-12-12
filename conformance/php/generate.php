<?php

/**
 * The PHP oracle for this port's conformance fixtures.
 *
 * Runs optiosteam/belgian-region-zip 1.0.0 directly and writes its exact outputs to
 * conformance/fixtures/. Never edit generated fixtures by hand.
 */

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

set_error_handler(static function (int $number, string $message, string $file = '', int $line = 0): bool {
    throw new ErrorException($message, 0, $number, $file, $line);
});

use Composer\InstalledVersions;
use Optios\BelgianRegionZip\BelgianRegionZipHelper;
use Optios\BelgianRegionZip\Exception\InvalidIso3166RegionCodeException;
use Optios\BelgianRegionZip\Exception\ZipcodeDoesNotBelongToRegionException;

const GENERATOR = 'conformance/php/generate.php';
const FORMAT_VERSION = 1;
const UPSTREAM_PACKAGE = 'optiosteam/belgian-region-zip';
const WITHOUT_CASES = ['manifest.json', 'inventory.json'];

$outDir = dirname(__DIR__) . '/fixtures';
if (! is_dir($outDir)) {
    mkdir($outDir, 0775, true);
}

$written = [];

function encodeJson(mixed $value, int $flags = 0): string
{
    return json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR | $flags);
}

function writeJson(string $name, mixed $data): void
{
    global $outDir, $written;
    $written[$name] = true;
    file_put_contents("{$outDir}/{$name}", encodeJson($data, JSON_PRETTY_PRINT) . "\n");
}

function writeJsonl(string $name, iterable $rows): void
{
    global $outDir, $written;
    $written[$name] = true;
    $lines = [];
    foreach ($rows as $row) {
        $lines[] = encodeJson($row);
    }
    file_put_contents("{$outDir}/{$name}", implode("\n", $lines) . "\n");
}

function outcome(callable $call, bool $mayFail = false): array
{
    try {
        return ['ok' => true, 'value' => $call()];
    } catch (Throwable $e) {
        if (! $mayFail) {
            throw $e;
        }
        return [
            'ok' => false,
            'exception' => $e::class,
            'message' => $e->getMessage(),
        ];
    }
}

function pairs(array $values): array
{
    $out = [];
    foreach ($values as $key => $value) {
        $out[] = [$key, $value];
    }
    return $out;
}

// ---------------------------------------------------------------------------
// 1. Inventory: every public method and property declared by the package.
// ---------------------------------------------------------------------------
$inventory = ['methods' => [], 'properties' => []];
foreach ([
    BelgianRegionZipHelper::class,
    InvalidIso3166RegionCodeException::class,
    ZipcodeDoesNotBelongToRegionException::class,
] as $class) {
    $ref = new ReflectionClass($class);
    foreach ($ref->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
        if ($method->getDeclaringClass()->getName() !== $class) {
            continue;
        }
        $inventory['methods'][] = $class . '::' . $method->getName();
    }
    foreach ($ref->getProperties(ReflectionProperty::IS_PUBLIC) as $prop) {
        if ($prop->getDeclaringClass()->getName() !== $class) {
            continue;
        }
        $inventory['properties'][] = $class . '::$' . $prop->getName();
    }
}
sort($inventory['methods']);
sort($inventory['properties']);
writeJson('inventory.json', $inventory);

// ---------------------------------------------------------------------------
// 2. Regions: BelgianRegionZipHelper::getRegions().
// ---------------------------------------------------------------------------
$regions = BelgianRegionZipHelper::getRegions();
writeJson('regions.json', [
    'cases' => [
        [
            'id' => 'regions:list',
            'value' => pairs($regions),
        ],
    ],
]);

// ---------------------------------------------------------------------------
// 3. Zip codes by region ISO code: all 11 regions, case folding, and errors.
// ---------------------------------------------------------------------------
$zipCases = [];
foreach (array_keys($regions) as $isoCode) {
    $zipCases[] = [
        'id' => "zipcodes:region:{$isoCode}",
        'input' => $isoCode,
        'outcome' => outcome(fn () => BelgianRegionZipHelper::getZipCodesByRegionIsoCode($isoCode)),
    ];
}

foreach ([
    'lower-be-bru' => 'be-bru',
    'mixed-be-vwv' => 'Be-VwV',
    'lower-be-wlg' => 'be-wlg',
] as $slug => $input) {
    $zipCases[] = [
        'id' => "zipcodes:case:{$slug}",
        'input' => $input,
        'outcome' => outcome(fn () => BelgianRegionZipHelper::getZipCodesByRegionIsoCode($input)),
    ];
}

foreach ([
    'unknown' => 'BE-XXX',
    'lower-unknown' => 'be-xxx',
    'empty' => '',
    'region-level' => 'BE-VLG',
    'whitespace' => ' BE-BRU ',
] as $slug => $input) {
    $zipCases[] = [
        'id' => "zipcodes:invalid:{$slug}",
        'input' => $input,
        'outcome' => outcome(
            fn () => BelgianRegionZipHelper::getZipCodesByRegionIsoCode($input),
            mayFail: true
        ),
    ];
}

writeJson('zipcodes.json', ['cases' => $zipCases]);

// ---------------------------------------------------------------------------
// 4. Full postcode sweep: every one of the 1,146 postcodes across all 3 modes.
// ---------------------------------------------------------------------------
$sweepRows = [];
foreach (array_keys($regions) as $isoCode) {
    $zips = BelgianRegionZipHelper::getZipCodesByRegionIsoCode($isoCode);
    foreach ($zips as $zip) {
        $sweepRows[] = [
            'id' => "municipalities:zip:{$zip}",
            'zip' => $zip,
            'region' => $isoCode,
            'both' => BelgianRegionZipHelper::getMunicipalitiesByZipCode($zip),
            'nl' => BelgianRegionZipHelper::getMunicipalitiesByZipCode($zip, $isoCode, 'nl'),
            'fr' => BelgianRegionZipHelper::getMunicipalitiesByZipCode($zip, $isoCode, 'fr'),
        ];
    }
}
writeJsonl('municipalities.jsonl', $sweepRows);

// ---------------------------------------------------------------------------
// 5. Edge cases for getMunicipalitiesByZipCode().
// ---------------------------------------------------------------------------
$edgeSpecs = [
    // Language selection and case-insensitivity
    ['municipalities:lang:nl-lower', 1000, null, 'nl', false],
    ['municipalities:lang:nl-upper', 1000, null, 'NL', false],
    ['municipalities:lang:nl-mixed', 1000, null, 'Nl', false],
    ['municipalities:lang:fr-lower', 1000, null, 'fr', false],
    ['municipalities:lang:fr-upper', 1000, null, 'FR', false],
    ['municipalities:lang:fr-mixed', 1000, null, 'Fr', false],
    ['municipalities:lang:null', 1000, null, null, false],
    ['municipalities:lang:fallback-en', 1000, null, 'en', false],
    ['municipalities:lang:fallback-de', 1000, null, 'de', false],
    ['municipalities:lang:fallback-empty', 1000, null, '', false],
    // Upstream non-Brussels nl vs fr differences and double-encoded UTF-8 preserved verbatim
    ['municipalities:lang:diff-non-brussels-nl', 1348, null, 'nl', false],
    ['municipalities:lang:diff-non-brussels-fr', 1348, null, 'fr', false],
    ['municipalities:lang:mojibake-nl', 1341, null, 'nl', false],
    ['municipalities:lang:mojibake-fr', 1341, null, 'fr', false],
    // Valid region filter (exact and mixed case)
    ['municipalities:region:match-exact', 8000, 'BE-VWV', 'nl', false],
    ['municipalities:region:match-mixed-case', 8000, 'BE-Vwv', 'nl', false],
    ['municipalities:region:match-lower-both', 1000, 'be-bru', null, false],
    ['municipalities:region:match-fr', 1050, 'BE-BRU', 'fr', false],
    // Valid region mismatch -> ZipcodeDoesNotBelongToRegionException
    ['municipalities:region:mismatch-other-region', 8000, 'BE-BRU', null, true],
    ['municipalities:region:mismatch-lower-region', 8000, 'be-bru', 'nl', true],
    ['municipalities:region:mismatch-nonexistent-zip', 9999, 'BE-BRU', null, true],
    ['municipalities:region:mismatch-zero-zip', 0, 'BE-VAN', 'fr', true],
    // Unrecognized region falls back to scanning all regions
    ['municipalities:region-invalid:existing-zip', 1000, 'INVALID', null, false],
    ['municipalities:region-invalid:existing-zip-nl', 8000, 'BE-XXX', 'nl', false],
    ['municipalities:region-invalid:empty-region', 1000, '', 'fr', false],
    ['municipalities:region-invalid:nonexistent-zip', 9999, 'INVALID', null, false],
    // Missing zip codes without region -> null
    ['municipalities:missing:zero', 0, null, null, false],
    ['municipalities:missing:below-range', 999, null, null, false],
    ['municipalities:missing:gap', 1001, null, null, false],
    ['municipalities:missing:above-range', 9999, null, null, false],
];

$edgeCases = [];
foreach ($edgeSpecs as [$id, $zip, $regionIso, $lang, $mayFail]) {
    $edgeCases[] = [
        'id' => $id,
        'zip' => $zip,
        'region' => $regionIso,
        'language' => $lang,
        'outcome' => outcome(
            fn () => BelgianRegionZipHelper::getMunicipalitiesByZipCode($zip, $regionIso, $lang),
            mayFail: $mayFail
        ),
    ];
}

writeJson('municipalities_edges.json', ['cases' => $edgeCases]);

// ---------------------------------------------------------------------------
// 6. Manifest and cleanup of stale files.
// ---------------------------------------------------------------------------
$caseCount = 0;
foreach (glob("{$outDir}/*") ?: [] as $path) {
    $base = basename($path);
    if (! isset($written[$base]) && $base !== 'manifest.json') {
        unlink($path);
        continue;
    }
    if (in_array($base, WITHOUT_CASES, true)) {
        continue;
    }
    if (str_ends_with($base, '.jsonl')) {
        $lines = file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [];
        $caseCount += count($lines);
    } elseif (str_ends_with($base, '.json')) {
        $doc = json_decode((string) file_get_contents($path), true, 512, JSON_THROW_ON_ERROR);
        $caseCount += count($doc['cases'] ?? []);
    }
}

$installedRef = InstalledVersions::getReference(UPSTREAM_PACKAGE);

writeJson('manifest.json', [
    'generator' => GENERATOR,
    'php' => PHP_VERSION,
    'packages' => [
        UPSTREAM_PACKAGE => InstalledVersions::getPrettyVersion(UPSTREAM_PACKAGE),
    ],
    'upstream_commit' => $installedRef,
    'format_version' => FORMAT_VERSION,
    'cases' => $caseCount,
]);
