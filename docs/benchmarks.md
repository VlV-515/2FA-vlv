# Swift 1.0.0 and Rust 2.0.0

Both release builds, on the same Apple silicon Mac with macOS 27, on December 21, 2026. Same vault with 9 fictional accounts, 8 of them with a countdown.

| | Swift 1.0.0 | Rust 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| CPU with the codes on screen | 14 % of a core | 5 % of a core | Rust, about a third |
| CPU with every window closed | not measured | 0.3 % of a core | |
| Time to first window | 329 ms | 367 ms | Swift, 38 ms less |
| Memory with the window open | 37 MB | 95 MB: app 38, web view 57 | Swift |
| Memory with every window closed | not measured | 57 MB: app 37, WebKit helpers 20 | |
| App size | 2.7 MB | 9.3 MB | Swift |

The rules alone, with 200 accounts:

| | Swift 1.0.0 | Rust 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| All 200 codes | 1.30 ms | 0.13 ms | Rust, 10 times |
| Search | 0.21 ms | 0.02 ms | Rust, 11 times |
| Read the vault | 1.20 ms | 0.13 ms | Rust, 9 times |
| Read a LastPass backup | 1.48 ms | 0.40 ms | Rust, 4 times |
| Mark a favorite and save | 1.6 ms | 2.6 ms | Swift, 1 ms less |

## What it means

- The difference in the rules is below what a person notices. It is not the speed of the whole app.
- The CPU matters more: the Swift version draws each row four times per second, and this one once.
- The web view explains the memory and the size. Its page process ends when the last window closes; two small WebKit helpers stay.
- Saving is slower on purpose. The new version waits until the disk has the new file before it replaces the old one, so a power cut cannot damage the vault.

## Method

- CPU and memory: two runs of each version in the order Swift, Rust, Rust, Swift, opened the same way. Memory (`footprint`) 4 seconds after opening, then CPU time over 8 seconds. Both include the WebKit processes.
- Start: median of 8 starts of each version, in alternation, until macOS lists the window. The contents of the web view appear a moment later, which this does not measure.
- Closed windows: one run of a build with a test channel to close the window.
- Rules: best of 7 rounds of 20 to 50 calls, two runs. Rust: `cargo run --release -p twofa-core --example bench`. Swift: the sources in `legacy/swift`, compiled with `-O`.
- Not compared: the time from a click to a visible change, and the menu bar list.
