//! Times how long each page takes to build and render.

use gaud::{Buffer, Render};
use gaud_bench::data::Universe;
use gaud_bench::{App, Page, Who};
use std::hint::black_box;
use std::time::{Duration, Instant};

/// How many times a page is rendered before its `Html` is built again.
///
/// A template can put more into the scope while it's rendered, which is only
/// given back by a reset, so the render-only loop can't run on one `Html`
/// forever.
const RENDERS_PER_BUILD: u32 = 64;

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

/// The scope and output of one worker, which a server would reuse for every request.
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
            app.scope.reset();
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

    /// Renders the page `rounds` times and returns how long that took, without the builds.
    fn render(&mut self, page: &Page, rounds: u32) -> Duration {
        let mut out = std::mem::take(&mut self.out);
        let app = self.app(page.who);
        let mut took = Duration::ZERO;
        let mut left = rounds;
        while left > 0 {
            let renders = left.min(RENDERS_PER_BUILD);
            left -= renders;
            app.scope.reset();
            let html = black_box(page).build(app);
            let start = Instant::now();
            for _ in 0..renders {
                out.clear();
                let mut buf = Buffer::from_string(out);
                black_box(&html).render_to(&mut buf);
                out = buf.into_string();
                black_box(&out);
            }
            took += start.elapsed();
        }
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
        "{:<34} {:>9} {:>14} {:>12} {:>9}",
        "page", "bytes", "build+render", "render", "MB/s"
    );
    let (mut bytes, mut full, mut rendering) = (0, 0.0, 0.0);
    for page in &pages {
        let size = bench.output(page).len();
        let both = measure(&options, |rounds| bench.build_and_render(page, rounds));
        let render = measure(&options, |rounds| bench.render(page, rounds));
        println!(
            "{:<34} {:>9} {:>11.0} ns {:>9.0} ns {:>9.0}",
            page.name,
            size,
            both,
            render,
            size as f64 / both * 1e3
        );
        bytes += size;
        full += both;
        rendering += render;
    }
    println!(
        "{:<34} {:>9} {:>11.0} ns {:>9.0} ns {:>9.0}",
        "total",
        bytes,
        full,
        rendering,
        bytes as f64 / full * 1e3
    );
}
