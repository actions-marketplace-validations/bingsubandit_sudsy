import click
from click.termui import confirm_or_exit
from click.testing import CliRunner


def test_confirm_or_exit() -> None:
    @click.command()
    def cli():
        confirm_or_exit("Go on?", code=4)
        click.echo("done")

    runner = CliRunner()
    result = runner.invoke(cli, input="y\n")
    assert result.exit_code == 0 and "done" in result.output
    result = runner.invoke(cli, input="n\n")
    assert result.exit_code == 4 and "done" not in result.output
