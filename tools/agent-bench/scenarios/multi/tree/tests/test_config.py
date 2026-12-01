from app.config import load
from app.main import main


def test_load_merges_defaults(tmp_path):
    path = tmp_path / "s.yaml"
    path.write_text("app:\n  port: 1\n")
    settings = load(path)
    assert (settings["port"], settings["workers"]) == (1, 2)


def test_main_prints_the_port(capsys, tmp_path):
    path = tmp_path / "s.yaml"
    path.write_text("app:\n  port: 7\n")
    assert main(["--config", str(path)]) == 0
    assert "port 7" in capsys.readouterr().out
