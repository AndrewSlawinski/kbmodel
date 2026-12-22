use kbmodel_repl::repl::Repl;
use std::path::Path;

fn main()
{
    // The data directory is resolved here, at the edge: `static/`
    // relative to the working directory. A packaged GUI resolves its
    // install directory instead — nothing below this line needs to
    // know how data is found.
    let mut repl = match Repl::new(Path::new("static"))
    {
        | Ok(repl) => repl,
        | Err(e) =>
        {
            eprintln!("kbmodel: {e}");

            std::process::exit(1);
        },
    };

    if let Err(e) = repl.run()
    {
        eprintln!("kbmodel: {e}");

        std::process::exit(1);
    }
}
