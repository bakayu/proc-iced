mod cpu;

use std::time::Duration;

use cpu::{CpuSampler, CpuStats};
use iced::widget::progress_bar::{danger, primary, warning};
use iced::{
    Element,
    Length::Fill,
    Subscription, Theme,
    futures::stream,
    widget::{Column, column, progress_bar, row, text},
};

struct SystemMonitor {
    cpu_stats: Option<CpuStats>,
}

#[derive(Debug, Clone)]
enum Message {
    CpuStatSampled(Result<Option<CpuStats>, String>),
}

fn main() -> iced::Result {
    iced::application(
        SystemMonitor::new,
        SystemMonitor::update,
        SystemMonitor::view,
    )
    .subscription(SystemMonitor::subscription)
    .title("System Monitor")
    .run()
}

impl SystemMonitor {
    fn new() -> Self {
        Self { cpu_stats: None }
    }

    fn subscription(&self) -> Subscription<Message> {
        cpu_subscription()
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::CpuStatSampled(Ok(stats)) => {
                self.cpu_stats = stats;
            }

            Message::CpuStatSampled(Err(e)) => {
                eprint!("Sampling Error: {e}");
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let cpu_stats = self.cpu_stats.clone().unwrap_or_default();

        let total_cpu_usage = column![
            text("Total CPU Usage"),
            progress_bar(0.0..=100.0, cpu_stats.total as f32)
                .style(move |theme| core_bar_style(theme, cpu_stats.total))
        ];

        // collect owned per-core values (usize, f64)
        let per_core_values: Vec<(usize, f64)> = cpu_stats
            .per_core
            .iter()
            .enumerate()
            .map(|(i, u)| (i, *u))
            .collect();

        let per_core_rows: Vec<Element<Message>> = per_core_values
            .chunks(4)
            .map(|chunk| {
                let bars: Vec<Element<Message>> = chunk
                    .iter()
                    .map(|(i, usage)| {
                        let usage_val = *usage;
                        column![
                            text!("Core {i}"),
                            progress_bar(0.0..=100.0, usage_val as f32)
                                .style(move |theme| core_bar_style(theme, usage_val))
                        ]
                        .width(Fill)
                        .into()
                    })
                    .collect();
                row(bars).spacing(10).into()
            })
            .collect();

        let per_core_grid = Column::with_children(per_core_rows).spacing(10);

        column![total_cpu_usage, per_core_grid]
            .spacing(10)
            .padding(10)
            .into()
    }
}

fn cpu_subscription() -> Subscription<Message> {
    Subscription::run(cpu_stream)
}

fn cpu_stream() -> impl stream::Stream<Item = Message> {
    stream::unfold(CpuSampler::new(), |mut sampler| async move {
        tokio::time::sleep(Duration::from_secs(1)).await;

        let result = sampler.sample().await.map_err(|e| e.to_string());

        Some((Message::CpuStatSampled(result), sampler))
    })
}

fn core_bar_style(theme: &Theme, usage: f64) -> progress_bar::Style {
    if usage < 50.0 {
        primary(theme)
    } else if usage < 80.0 {
        warning(theme)
    } else {
        danger(theme)
    }

    // progress_bar::Style {
    //     background: Background::Color(Color::from_rgb(0.2, 0.2, 0.2)),
    //     bar: Background::Color(color),
    //     border: Border::default(),
    // }
}
