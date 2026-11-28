import click
from click.testing import CliRunner
from click.utils import exit_from


def test_exit_from() -> None:
    @click.command()
    @click.argument("n", type=int)
    def cli(n):
        exit_from(lambda x: x * 2, n)

    runner = CliRunner()
    assert runner.invoke(cli, ["0"]).exit_code == 0
    assert runner.invoke(cli, ["3"]).exit_code == 6


def test_exit_from_none() -> None:
    @click.command()
    def cli():
        exit_from(lambda: None)

    assert CliRunner().invoke(cli).exit_code == 0
