//! Times how long each page takes to build and render, with a new scope
//! for every time as a request would have.

use gaud::{Buffer, Render, Scope};
use gaud_bench::data::Universe;
use gaud_bench::{App, Page, Who};
use std::hint::black_box;
use std::time::{Duration, Instant};

struct Options {
    list: bool,
    dump: Option<String>,
    /// How long one sample runs for.
    sample: Duration,
    samples: usize,
    filter: Option<String>,
}

fn options() -> Options {
    let mut options = Options {
        list: false,
        dump: None,
        sample: Duration::from_millis(60),
        samples: 9,
        filter: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list" => options.list = true,
            "--quick" => {
                options.sample = Duration::from_millis(10);
                options.samples = 3;
            }
            "--dump" => options.dump = Some(args.next().expect("--dump takes a directory")),
            "--help" | "-h" => {
                println!("usage: gaud_bench [--list] [--quick] [--dump <dir>] [name filter]");
                std::process::exit(0);
            }
            flag if flag.starts_with('-') => {
                eprintln!("unknown option {flag}");
                std::process::exit(2);
            }
            _ => options.filter = Some(arg),
        }
    }
    options
}

/// What one worker of a server has. The output is reused for every request,
/// and each request gets a scope of its own.
struct Bench {
    apps: Vec<(Who, App)>,
    out: String,
}

impl Bench {
    fn app(&mut self, who: Who) -> &mut App {
        let found = self.apps.iter_mut().find(|(of, _)| *of == who);
        &mut found.expect("there is an app for everyone").1
    }

    /// Builds and renders the page `rounds` times, and returns how long that took.
    fn build_and_render(&mut self, page: &Page, rounds: u32) -> Duration {
        let mut out = std::mem::take(&mut self.out);
        let app = self.app(page.who);
        let start = Instant::now();
        for _ in 0..rounds {
            app.scope = Scope::new();
            out.clear();
            let mut buf = Buffer::from_string(out);
            black_box(page).build(app).render_to(&mut buf);
            out = buf.into_string();
            black_box(&out);
        }
        let took = start.elapsed();
        self.out = out;
        took
    }

    fn output(&mut self, page: &Page) -> &str {
        self.build_and_render(page, 1);
        &self.out
    }
}

/// Returns the median time of one round in nanoseconds.
fn measure(options: &Options, mut run: impl FnMut(u32) -> Duration) -> f64 {
    // Doubles the rounds until a sample takes long enough to time well.
    let mut rounds = 1;
    loop {
        let took = run(rounds);
        if took >= options.sample || rounds >= 1 << 24 {
            break;
        }
        let wanted = options.sample.as_secs_f64() / took.as_secs_f64().max(1e-9);
        rounds = ((f64::from(rounds) * wanted * 1.1) as u32).clamp(rounds + 1, rounds * 16);
    }

    let mut samples: Vec<f64> = (0..options.samples)
        .map(|_| run(rounds).as_secs_f64() * 1e9 / f64::from(rounds))
        .collect();
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn main() {
    let options = options();
    let universe = Universe::new();
    let mut bench = Bench {
        apps: Who::ALL
            .into_iter()
            .map(|who| (who, who.app(&universe)))
            .collect(),
        out: String::new(),
    };
    let pages: Vec<Page> = gaud_bench::pages()
        .into_iter()
        .filter(|page| {
            options
                .filter
                .as_ref()
                .is_none_or(|filter| page.name.contains(filter.as_str()))
        })
        .collect();

    if options.list {
        for page in &pages {
            println!("{:<34} {}", page.name, page.route);
        }
        return;
    }

    if let Some(dir) = &options.dump {
        std::fs::create_dir_all(dir).expect("the directory can be created");
        for page in &pages {
            let path = format!("{dir}/{}.html", page.name);
            std::fs::write(&path, bench.output(page)).expect("the page can be written");
        }
        println!("wrote {} pages to {dir}", pages.len());
        return;
    }

    println!(
        "{:<34} {:>9} {:>14} {:>9}",
        "page", "bytes", "build+render", "MB/s"
    );
    let (mut bytes, mut total) = (0, 0.0);
    for page in &pages {
        let size = bench.output(page).len();
        let took = measure(&options, |rounds| bench.build_and_render(page, rounds));
        println!(
            "{:<34} {:>9} {:>11.0} ns {:>9.0}",
            page.name,
            size,
            took,
            size as f64 / took * 1e3
        );
        bytes += size;
        total += took;
    }
    println!(
        "{:<34} {:>9} {:>11.0} ns {:>9.0}",
        "total",
        bytes,
        total,
        bytes as f64 / total * 1e3
    );
}
