import click
from click.testing import CliRunner
from click.utils import exit_if


def test_exit_if() -> None:
    @click.command()
    @click.argument("n", type=int)
    def cli(n):
        exit_if(n > 3, 5)
        click.echo("kept going")

    runner = CliRunner()
    result = runner.invoke(cli, ["2"])
    assert result.exit_code == 0 and "kept going" in result.output
    result = runner.invoke(cli, ["4"])
    assert result.exit_code == 5 and "kept going" not in result.output
