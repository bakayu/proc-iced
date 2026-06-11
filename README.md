# proc-iced

A system monitor that displays real-time CPU usage (total and per-core) using Rust, the Iced GUI framework, and Linux procfs.

![sample image](./assets/images/image.png)

## How It Works

### Iced Framework

Iced is a cross-platform GUI framework that works through a reactive update cycle:

1. **State** - The `SystemMonitor` struct holds the current CPU stats
2. **Messages** - User events and external updates (like CPU samples) are represented as the `Message` enum
3. **Update** - The `update()` function takes the current state and a message, then returns a new state
4. **View** - The `view()` function renders the current state as UI widgets

When an event occurs, it triggers an update, which produces a new state, which the view function renders. This cycle repeats, creating a responsive interface.

### CPU Usage Calculation with procfs

CPU usage is calculated by sampling `/proc/stat` at two different times and computing the delta:

1. **First Sample** - `CpuSampler` reads the raw CPU time counters from procfs using the `procfs` crate
2. **Store Previous** - The sampler remembers the previous counters
3. **Second Sample** - On the next call, it reads the current counters
4. **Calculate Delta** - The difference in time spent in each state (user, system, idle, etc.) is calculated between the two samples
5. **Compute Percentage** - CPU usage is derived as: `(total_delta - idle_delta - iowait_delta) / total_delta * 100`

The first sample always returns `None` (no data to compare against). Subsequent samples return the usage percentage clamped between 0 and 100. This is done for both total CPU and per-core CPU.

### Subscriptions for Live Updates

Subscriptions drive the continuous refresh of CPU data:

1. **Stream Creation** - `cpu_stream()` creates an async stream that:
   - Sleeps for 1 second
   - Calls `sampler.sample()` to fetch new CPU stats
   - Emits a `Message::CpuStatSampled` with the result
2. **Subscription Registration** - The `subscription()` method registers this stream with the app
3. **Update Loop** - Each message from the stream is passed to `update()`, which updates the state
4. **Render Loop** - Iced automatically re-renders the view after each update, showing the new CPU percentages

The stream runs continuously in the background, sampling every second. This creates the live-updating display without blocking the UI.

## Building and Running

```bash
cargo build --release
cargo run