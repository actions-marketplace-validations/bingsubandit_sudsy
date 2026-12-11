from app.config import load
from app.main import main


def test_log_format_defaults_to_text(tmp_path):
    path = tmp_path / "s.yaml"
    path.write_text("app:\n  port: 1\n")
    assert load(path)["log_format"] == "text"


def test_main_prints_the_log_format(capsys, tmp_path):
    path = tmp_path / "s.yaml"
    path.write_text("app:\n  log_format: json\n")
    assert main(["--config", str(path)]) == 0
    assert "log format json" in capsys.readouterr().out
