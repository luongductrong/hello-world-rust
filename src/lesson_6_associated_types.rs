pub fn run() {
    let text_worker = TextWorker {
        content: "Hello Rust".to_string(),
    };
    let num_worker = ComputeWorker { number: 6 };

    println!("{}", run_worker(text_worker));
    println!("{}", run_worker(num_worker));

    let job = Box::new(PrintJob {
        text: "Rust says hello".to_string(),
    });
    // This time I didn't need to annotate job's type like in the dyn Trait lesson; I let the compiler infer Box<PrintJob>.
    // dispatch_job accepts Box<dyn ThreadSafeJob + Send + Sync> and still accepts Box<PrintJob> normally?
    dispatch_job(job);
}

trait Worker {
    type Response;

    fn perform(&self) -> Self::Response;
    fn name(&self) -> &str;
}

trait ThreadSafeJob {
    fn run_job(&self);
}

struct TextWorker {
    content: String,
}
struct ComputeWorker {
    number: u64,
}

struct PrintJob {
    text: String,
}

impl Worker for TextWorker {
    type Response = String;

    fn name(&self) -> &str {
        "Text Processor"
    }
    fn perform(&self) -> Self::Response {
        self.content.to_uppercase()
    }
}

impl Worker for ComputeWorker {
    type Response = u64;

    fn name(&self) -> &str {
        "Arithmetic Calculator"
    }
    fn perform(&self) -> Self::Response {
        let mut sum = 0_u64;

        for i in 1..self.number {
            sum = sum.saturating_add(i);
        }
        sum.saturating_add(self.number)
    }
}

impl ThreadSafeJob for PrintJob {
    fn run_job(&self) {
        println!("{}", self.text);
    }
}

fn run_worker<W>(worker: W) -> W::Response
where
    W: Worker,
{
    println!("{}", worker.name());
    worker.perform()
}

fn dispatch_job(job: Box<dyn ThreadSafeJob + Send + Sync>) {
    job.run_job();
}
