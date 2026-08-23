macro_rules! debug_time {
    ($($arg:tt)*) => {{
        match cfg!(debug_assertions) {
            true => {
                use std::time::Instant;

                let now = Instant::now();
                let ret = $($arg)*;
                let elapsed = now.elapsed();

                println!("[{}:{}:{}] '{}' took {:.3?}",
                    file!(),
                    line!(),
                    column!(),
                    stringify!($($arg)*),
                    elapsed,
                );

                ret
            },
            false => $($arg)*,
        }

    }}
}
