"""Run the conformance features against the Python and TypeScript SDKs.

    python3 conformance/run.py --python-sdk python --ts-sdk typescript   # both SDKs
    python3 conformance/run.py --only python --python-sdk python
    python3 conformance/run.py --only typescript --ts-sdk typescript

Prints a pass/fail table per feature and SDK, then each failure's step with
its expected and actual values. Exits 0 only when every feature passes on
every SDK run. The TypeScript checkout needs `npm ci` and
`npm run build:native` first.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Extras the harness needs beyond the SDK's core: the server and Media Streams.
PY_WITH = ["pytest", "fastapi", "uvicorn", "httpx", "python-multipart", "websockets"]


def run_python(sdk: Path) -> dict[str, list[str]]:
    """Failures per feature (an empty list is a pass)."""
    with tempfile.TemporaryDirectory() as tmp:
        report = Path(tmp) / "report.xml"
        cmd = ["uv", "run", "--no-project", "--with-editable", str(sdk)]
        for dep in PY_WITH:
            cmd += ["--with", dep]
        cmd += [
            "pytest",
            "-q",
            "-p",
            "no:cacheprovider",
            f"--junitxml={report}",
            str(HERE / "python"),
        ]
        subprocess.run(cmd, cwd=HERE, check=False)
        if not report.exists():
            sys.exit("the Python harness did not run")
        results: dict[str, list[str]] = {}
        for case in ET.parse(report).iter("testcase"):
            name = case.get("name", "")
            feature = name[name.find("[") + 1 : -1]
            failure = case.find("failure")
            if failure is None:
                failure = case.find("error")
            results[feature] = [] if failure is None else [failure.get("message", "")]
        return results


def run_typescript(sdk: Path) -> dict[str, list[str]]:
    with tempfile.TemporaryDirectory() as tmp:
        report = Path(tmp) / "report.json"
        cmd = [
            "npx",
            "vitest",
            "--run",
            "--config",
            str(HERE / "ts" / "vitest.config.ts"),
            "--reporter=json",
            f"--outputFile={report}",
        ]
        subprocess.run(cmd, cwd=sdk, env={**_env(), "TAC_TS_SDK": str(sdk)}, check=False)
        if not report.exists():
            sys.exit("the TypeScript harness did not run")
        results: dict[str, list[str]] = defaultdict(list)
        for suite in json.loads(report.read_text())["testResults"]:
            for test in suite["assertionResults"]:
                feature, step = test["ancestorTitles"][0], test["title"]
                results[feature]  # a feature with no failures still shows up
                if test["status"] != "passed":
                    message = (test.get("failureMessages") or [""])[0].split("\n    at ")[0]
                    results[feature].append(f"{step}\n{message}")
        return dict(results)


def _env() -> dict[str, str]:
    import os

    return dict(os.environ)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--python-sdk", type=Path)
    parser.add_argument("--ts-sdk", type=Path)
    parser.add_argument("--only", choices=["python", "typescript"])
    args = parser.parse_args()

    runs: dict[str, dict[str, list[str]]] = {}
    if args.only != "typescript":
        if not args.python_sdk:
            parser.error("--python-sdk is required")
        runs["python"] = run_python(args.python_sdk.resolve())
    if args.only != "python":
        if not args.ts_sdk:
            parser.error("--ts-sdk is required")
        runs["typescript"] = run_typescript(args.ts_sdk.resolve())

    features = sorted({f for results in runs.values() for f in results})
    width = max(len(f) for f in features) + 2
    print("\n" + "feature".ljust(width) + "".join(sdk.ljust(12) for sdk in runs))
    for feature in features:
        cells = []
        for results in runs.values():
            failures = results.get(feature)
            cells.append("missing" if failures is None else "pass" if not failures else "FAIL")
        print(feature.ljust(width) + "".join(c.ljust(12) for c in cells))

    failed = False
    for sdk, results in runs.items():
        for feature in features:
            for failure in results.get(feature) or []:
                failed = True
                print(f"\n[{sdk}] {feature}\n{failure}")
    return 1 if failed or any(f not in r for r in runs.values() for f in features) else 0


if __name__ == "__main__":
    sys.exit(main())
