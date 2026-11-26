pub fn run() {
    let mut t1 = ProjectTask::new(1, "Pretend to study");
    let mut t2 = ProjectTask::new(2, "Yawn");
    let mut t3 = ProjectTask::new(3, "Go to sleep");

    t1.work(30, 199);
    t1.block("felt awkward");
    t1.unblock();
    t1.work(40, 139);

    t2.work(50, 400);
    t2.block("felt a bit shy");
    t2.unblock();
    t2.work(100, 400);

    t3.work(60, 10);
    t3.block("woke right up after spotting a bug");
    t3.unblock();
    t3.work(70, 12);

    let tasks = [t1, t2, t3];

    for task in &tasks {
        task.summary();
    }

    let total_minutes = ProjectTask::total_done_minutes(&tasks);

    println!("Total completed minutes: {total_minutes} (minutes)");

    if let Some(task) = ProjectTask::find_by_id(&tasks, 2) {
        // Using if let here to avoid returning early from the main function
        task.summary();
    }

    match ProjectTask::find_by_id(&tasks, 99) {
        None => println!("Not a chance!"),
        Some(task) => task.summary(),
    }

    let maybe_note = Some(String::from("Remember to commit code"));
    if let Some(text) = &maybe_note {
        println!("Note: {text}");
    }
    println!("Debug: {maybe_note:?}");
}

#[derive(Debug)]
enum TaskStatus {
    Todo,
    InProgress { progress_pct: u8 },
    Blocked(String),
    Done { minutes: u32 },
}

impl TaskStatus {
    fn describe(&self) -> String {
        match self {
            Self::Todo => String::from("I'll get to it, stop rushing me"),
            Self::Blocked(reason) => format!("Suddenly {reason}, so not doing it"),
            Self::InProgress { progress_pct } => {
                format!("Chill, already {progress_pct}% done, no rush")
            }
            Self::Done { minutes } => format!("Pfft, knocked it out in {minutes} minutes, thought it'd be hard"),
        }
    }

    fn advance(&mut self, add_pct: u8, minutes_if_done: u32) {
        match self {
            Self::Todo => {
                let pct = add_pct.min(100);
                if pct == 100 {
                    *self = Self::Done {
                        minutes: minutes_if_done,
                    };
                } else {
                    *self = Self::InProgress { progress_pct: pct };
                }
            }
            Self::InProgress { progress_pct } => {
                let new_pct = progress_pct.saturating_add(add_pct).min(100);
                if new_pct == 100 {
                    *self = Self::Done {
                        minutes: minutes_if_done,
                    };
                } else {
                    *progress_pct = new_pct;
                }
            }
            Self::Blocked(_) | Self::Done { .. } => {
                println!("Welp, can't make any more progress");
            }
        }
    }
}

#[derive(Debug)]
struct ProjectTask {
    id: u32,
    title: String,
    status: TaskStatus,
}

impl ProjectTask {
    fn new(id: u32, title: &str) -> Self {
        Self {
            id,
            title: title.to_string(),
            status: TaskStatus::Todo,
        }
    }

    fn work(&mut self, add_pct: u8, minutes_if_done: u32) {
        self.status.advance(add_pct, minutes_if_done);
    }

    fn block(&mut self, reason: &str) {
        self.status = TaskStatus::Blocked(reason.to_string());
    }

    fn unblock(&mut self) {
        let TaskStatus::Blocked(_) = &self.status else {
            return;
        };
        self.status = TaskStatus::Todo;
    }

    fn summary(&self) {
        println!("#{} [{}]: {}", self.id, self.title, self.status.describe());
    }

    fn find_by_id(tasks: &[ProjectTask], target_id: u32) -> Option<&ProjectTask> {
        // for task in tasks {
        //     if task.id == target_id {
        //         return Some(task);
        //     }
        // }
        // None
        // Or use the built-in method
        tasks.iter().find(|task| task.id == target_id)
    }

    fn done_minutes(&self) -> Option<u32> {
        let TaskStatus::Done { minutes } = self.status else {
            return None;
        };
        Some(minutes)
    }

    fn total_done_minutes(tasks: &[ProjectTask]) -> u32 {
        let mut total = 0;

        for task in tasks {
            total += task.done_minutes().unwrap_or(0);
        }
        total
    }
}
