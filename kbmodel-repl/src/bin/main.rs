use kbmodel_repl::repl::Repl;
use std::io;

fn main() -> io::Result<()>
{
    Repl::default().run()
}
