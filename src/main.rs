use std::fs;
use std::io::{self, Write};
use std::time::Instant;

#[derive(Debug, Clone)]
struct Show {
    title: String,
    show_type: String,
    rating: String,
    listed_in: String,
}

trait Sorter {
    fn sort(&self, data: &mut [Show]) -> u64;
    fn name(&self) -> &'static str;
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in line.chars() {
        match c {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(c),
        }
    }
    fields.push(current.trim().to_string());
    fields
}

fn load_dataset(path: &str) -> Vec<Show> {
    let content = fs::read_to_string(path).expect("Gagal membaca file csv");
    let mut shows = Vec::new();

    for line in content.lines().skip(1) {
        let cols = parse_csv_line(line);
        if cols.len() >= 11 {
            shows.push(Show {
                show_type: cols[1].clone(),
                title: cols[2].clone(),
                rating: cols[8].clone(),
                listed_in: cols[10].clone(),
            });
        }
    }
    shows
}

struct ShellSort;

impl Sorter for ShellSort {
    fn name(&self) -> &'static str {
        "Shell Short"
    }

    fn sort(&self, data: &mut [Show]) -> u64 {
        let n = data.len();
        let mut comparisons = 0;
        let mut gap = n / 2;

        while gap > 0 {
            for i in gap..n {
                let temp = data[i].clone();
                let mut j = i;

                while j >= gap {
                    comparisons += 1;
                    if data[j - gap].rating > temp.rating {
                        data[j] = data[j - gap].clone();
                        j -= gap;
                    } else {
                        break;
                    }
                }
                data[j] = temp;
            }
            gap /= 2;
        }
        comparisons
    }
}

struct MergeSort;

impl MergeSort {
    fn merge_sort(data: &mut [Show], comparisons: &mut u64) {
        let n = data.len();
        if n <= 1 {
            return;
        }

        let mid = n / 2;
        Self::merge_sort(&mut data[..mid], comparisons);
        Self::merge_sort(&mut data[mid..], comparisons);

        let mut temp = Vec::with_capacity(n);
        let mut i = 0;
        let mut j = mid;

        while i < mid && j < n {
            *comparisons += 1;
            if data[i].rating <= data[j].rating {
                temp.push(data[i].clone());
                i += 1;
            } else {
                temp.push(data[j].clone());
                j += 1;
            }
        }

        while i < mid {
            temp.push(data[i].clone());
            i += 1;
        }

        while j < n {
            temp.push(data[j].clone());
            j += 1;
        }

        for (k, item) in temp.into_iter().enumerate() {
            data[k] = item;
        }
    }
}

impl Sorter for MergeSort {
    fn name(&self) -> &'static str {
        "Merge Sort"
    }

    fn sort(&self, data: &mut [Show]) -> u64 {
        let mut comparisons = 0;
        Self::merge_sort(data, &mut comparisons);
        comparisons
    }
}

struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

fn shuffle(data: &mut [Show], seed: u64) {
    let mut rng = Xorshift64::new(seed);
    let n = data.len();
    for i in (1..n).rev() {
        let j = (rng.next_u64() as usize) % (i + 1);
        data.swap(i, j);
    }
}

fn run_single_sort(sorter: &dyn Sorter, base_data: &[Show]) {
    let mut data = base_data.to_vec();
    let start = Instant::now();
    let comparisons = sorter.sort(&mut data);
    let duration = start.elapsed();

    println!("\n[{}] Done", sorter.name());
    println!("Jumlah data   : {}", data.len());
    println!("Waktu execute: {:?} ({} ns)", duration, duration.as_nanos());
    println!("Perbandingan  : {}", comparisons);
    println!("\n10 data pertama:");
    for (idx, s) in data.iter().take(10).enumerate() {
        println!(
            "{}. [{}] {} | {} | {}",
            idx + 1,
            s.rating,
            s.title,
            s.show_type,
            s.listed_in
        );
    }
}

fn run_benchmark(shows: &[Show]) {
    let sizes = [100, 200, 400, 600, 800, 1000];
    let sorters: [&dyn Sorter; 2] = [&ShellSort, &MergeSort];
    let mut csv_output = String::from("n,scenario,algorithm,time_ns,comparisons\n");

    println!("\nMenjalankan benchmark untuk n = {:?}...\n", sizes);

    for &n in &sizes {
        let mut base: Vec<Show> = shows.iter().take(n).cloned().collect();

        let mut avg_case = base.clone();
        shuffle(&mut avg_case, 42);

        MergeSort.sort(&mut base);
        let best_case = base.clone();

        let mut worst_case = base.clone();
        worst_case.reverse();

        let scenarios = [
            ("best", best_case),
            ("average", avg_case),
            ("worst", worst_case),
        ];

        for (scenario_name, scenario_data) in &scenarios {
            for sorter in &sorters {
                let mut data = scenario_data.clone();
                let start = Instant::now();
                let comparisons = sorter.sort(&mut data);
                let elapsed_ns = start.elapsed().as_nanos();

                println!(
                    "n={:<4} | {:<7} | {:<10} | {:>10} ns | {} cmp",
                    n,
                    scenario_name,
                    sorter.name(),
                    elapsed_ns,
                    comparisons
                );

                csv_output.push_str(&format!(
                    "{},{},{},{},{}\n",
                    n,
                    scenario_name,
                    sorter.name(),
                    elapsed_ns,
                    comparisons
                ));
            }
        }
    }

    fs::write("benchmark_results.csv", csv_output).expect("Gagal menyimpan benchmark_results.csv");
    println!("\nHasil benchmark berhasil yuhuuu di benchmark_results.csv!");
}

fn main() {
    let shows = load_dataset("netflix_titles.csv");
    println!("Dataset Netflix dimuat: {} judul.", shows.len());

    loop {
        println!("\n Katalog Netflix: Sort by Rating ");
        println!("1. Urutkan dengan Shell sort ");
        println!("2. Urutkan dengan Merge sort ");
        println!("3. Jalankan Benchmark auto ");
        println!("0. Keluar");
        print!("Pilih menu: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "1" => run_single_sort(&ShellSort, &shows[..1000.min(shows.len())]),
            "2" => run_single_sort(&MergeSort, &shows[..1000.min(shows.len())]),
            "3" => run_benchmark(&shows),
            "0" => {
                println!("Keluar");
                break;
            }
            _ => println!("Pilihan tidak valid"),
        }
    }
}
