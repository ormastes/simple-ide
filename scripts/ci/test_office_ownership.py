"""Exercise the CLI on untracked and tracked files in a disposable repository."""
from pathlib import Path
import subprocess
import sys
import tempfile

checker = Path(__file__).with_name("check_office_ownership.py").resolve()
with tempfile.TemporaryDirectory() as tmp:
    repo = Path(tmp)
    subprocess.run(["git", "init", "-q", tmp], check=True)
    for name, blocked in [
        ("src/ide/sheets_compat.spl", False),
        ("src/llm_dashboard/tui/office_furniture.spl", False),
        ("src/office/word/new.spl", True),
        ("src/app/office_cli/main.spl", True),
        ("src/ide/office/word.spl", True),
        ("packages/simple-office/package.sdn", True),
        ("test/01_unit/app/office/word_spec.spl", True),
        ("test/03_system/plan_acceptance/office_cli_tui_ui_access_spec.spl", True),
        ("test/01_unit/app/ide/ide_office_integration_spec.spl", False),
        ("platform/mobile/tauri/dist/app.js", True),
        ("platform/desktop/word_frame.m", True),
    ]:
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("fixture\n")
        for stage in (False, True):
            if stage:
                subprocess.run(["git", "add", "--", name], cwd=repo, check=True)
            for cwd in (repo, path.parent):
                result = subprocess.run([sys.executable, str(checker)], cwd=cwd,
                                        capture_output=True, text=True)
                assert result.returncode == int(blocked), (name, cwd, result.stderr)
                if blocked:
                    assert name in result.stderr
        path.unlink()
    print("Office ownership checks passed")
