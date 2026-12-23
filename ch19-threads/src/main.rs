use std::{
    fs::File,
    io::{self, BufRead, BufReader, Cursor},
    thread,
};

fn word_count(reader: &mut dyn BufRead) -> io::Result<u32> {
    let mut count: u32 = 0;
    let mut in_word = false;

    for byte_result in std::io::Read::bytes(reader) {
        let byte = byte_result?;
        let is_word_byte = !byte.is_ascii_whitespace();

        if is_word_byte && !in_word {
            count += 1
        }

        in_word = is_word_byte;
    }

    Ok(count)
}

#[test]
fn test_word_count() {
    let cases = [
        ("", 0),
        ("hello", 1),
        ("hello world", 2),
        ("one two three", 3),
        ("hello ", 1),
        ("hello  world", 2),
        (" ", 0),
        ("hello\nworld", 2),
        (" \t\r\n ", 0),
        ("\t hello\r\nworld \n", 2),
    ];

    for (text, expected) in cases {
        let mut reader = Cursor::new(text);
        let actual = word_count(&mut reader).unwrap();

        assert_eq!(actual, expected, "input={text:?}");
    }
}

fn process_bufreaders<I, R, F, T>(inputs: I, process: F) -> Vec<(String, io::Result<T>)>
where
    I: IntoIterator<Item = (String, io::Result<R>)>,
    R: BufRead,
    F: Fn(&mut dyn BufRead) -> io::Result<T>,
{
    let mut results = Vec::new();

    for (label, reader_result) in inputs {
        let result = reader_result.and_then(|mut reader| process(&mut reader));
        results.push((label, result));
    }
    results
}

#[test]
fn test_process_bufreaders() {
    // (inputs: [(label, text)], expected: [(label, count)])
    type Case<'a> = (&'a [(&'a str, &'a str)], &'a [(&'a str, u32)]);

    let cases: &[Case<'_>] = &[
        (&[], &[]),
        (&[("empty", "")], &[("empty", 0)]),
        (
            &[("first", "hello world"), ("second", "one two three")],
            &[("first", 2), ("second", 3)],
        ),
    ];

    for &(inputs, expected) in cases {
        let readers = inputs
            .iter()
            .map(|&(label, text)| (label.to_owned(), Ok(Cursor::new(text))));

        let results = process_bufreaders(readers, word_count);

        let actual: Vec<(&str, u32)> = results
            .iter()
            .map(|(label, count)| (label.as_str(), *count.as_ref().unwrap()))
            .collect();

        assert_eq!(actual.as_slice(), expected, "inputs={inputs:?}",);
    }
}

#[test]
fn test_process_bufreaders_continues_after_errors() {
    let readers = vec![
        ("first".to_owned(), Ok(Cursor::new("hello world"))),
        (
            "missing".to_owned(),
            Err(io::Error::new(io::ErrorKind::NotFound, "missing input")),
        ),
        ("last".to_owned(), Ok(Cursor::new("hello"))),
    ];

    let results = process_bufreaders(readers, word_count);

    assert_eq!(results.len(), 3);
    assert_eq!(results[0].0, "first");
    assert_eq!(*results[0].1.as_ref().unwrap(), 2);
    assert_eq!(results[1].0, "missing");
    assert_eq!(
        results[1].1.as_ref().unwrap_err().kind(),
        io::ErrorKind::NotFound,
    );
    assert_eq!(results[2].0, "last");
    assert_eq!(*results[2].1.as_ref().unwrap(), 1);
}

fn split_into_chunks<I>(inputs: I, chunks: usize) -> impl Iterator<Item = Vec<I::Item>>
where
    I: IntoIterator,
    I::IntoIter: ExactSizeIterator,
{
    let mut iter = inputs.into_iter();
    let len = iter.len();

    let chunks = chunks.max(1).min(len);

    let (base_size, remainder) = if chunks == 0 {
        (0, 0)
    } else {
        (len / chunks, len % chunks)
    };

    (0..chunks).map(move |i| {
        let chunk_size = base_size + usize::from(i < remainder);
        iter.by_ref().take(chunk_size).collect()
    })
}

#[test]
fn test_split_into_chunks() {
    // (requested chunks, input length, expected chunk lengths)
    let cases: &[(usize, usize, &[usize])] = &[
        (8, 10, &[2, 2, 1, 1, 1, 1, 1, 1]),
        (3, 10, &[4, 3, 3]),
        (3, 11, &[4, 4, 3]),
        (8, 2, &[1, 1]),
        (3, 0, &[]),
        (0, 3, &[3]),
        (0, 0, &[]),
        (1, 0, &[]),
        (1, 3, &[3]),
        (3, 6, &[2, 2, 2]),
    ];

    for &(requested, input_length, expected) in cases {
        let actual: Vec<usize> = split_into_chunks(vec![0; input_length], requested)
            .map(|chunk| chunk.len())
            .collect();

        assert_eq!(
            actual, expected,
            "requested={requested}, input_length={input_length}"
        )
    }
}

#[test]
fn test_split_into_chunks_preserves_elements() {
    let input = vec!["first".to_owned(), "second".to_owned(), "third".to_owned()];
    let expected = input.clone();
    let actual: Vec<String> = split_into_chunks(input, 2).flatten().collect();

    assert_eq!(actual, expected);
}

fn process_bufreaders_in_par<I, S, R, P, F, T>(
    inputs: I,
    prepare: P,
    process: F,
    threads: usize,
) -> io::Result<Vec<(String, io::Result<T>)>>
where
    I: IntoIterator<Item = (String, S)>,
    I::IntoIter: ExactSizeIterator,
    S: Send,
    R: BufRead,
    P: Fn(S) -> io::Result<R> + Sync,
    F: Fn(&mut dyn BufRead) -> io::Result<T> + Sync,
    T: Send,
{
    let worklists = split_into_chunks(inputs, threads);

    thread::scope(|scope| {
        let mut handles = Vec::new();

        for worklist in worklists {
            let prepare = &prepare;
            let process = &process;

            handles.push(scope.spawn(move || {
                let readers = worklist
                    .into_iter()
                    .map(|(label, input)| (label, prepare(input)));

                process_bufreaders(readers, process)
            }))
        }

        let batches: Vec<_> = handles
            .into_iter()
            .map(|handle| handle.join())
            .collect();

        let mut results = Vec::new();

        for batch in batches {
            let batch = batch
                .map_err(|_| io::Error::other("worker thread panicked"))?;
            results.extend(batch);
        }
        Ok(results)
    })
}

fn filename_to_bufreader(filename: String) -> io::Result<BufReader<File>> {
    File::open(filename).map(BufReader::new)
}

#[test]
fn test_process_bufreaders_in_par() -> io::Result<()> {
    for threads in [0, 1, 2, 8] {
        let inputs = vec![
            ("first".to_owned(), "hello world"),
            ("empty".to_owned(), ""),
            ("last".to_owned(), "one two three"),
        ];

        let results = process_bufreaders_in_par(
            inputs,
            |text| Ok(Cursor::new(text)),
            word_count,
            threads,
        )?;

        let actual: Vec<_> = results
            .into_iter()
            .map(|(label, count)| (label, count.unwrap()))
            .collect();

        assert_eq!(
            actual,
            vec![
                ("first".to_owned(), 2),
                ("empty".to_owned(), 0),
                ("last".to_owned(), 3),
            ],
            "threads={threads}",
        );
    }

    Ok(())
}

#[test]
fn test_process_bufreaders_in_par_empty() -> io::Result<()> {
    let inputs: Vec<(String, &str)> = Vec::new();
    let results = process_bufreaders_in_par(
        inputs,
        |text| Ok(Cursor::new(text)),
        word_count,
        8,
    )?;

    assert!(results.is_empty());
    Ok(())
}

#[test]
fn test_process_bufreaders_in_par_continues_after_errors() -> io::Result<()> {
    let inputs = vec![
        ("first".to_owned(), 0),
        ("prepare-error".to_owned(), 1),
        ("process-error".to_owned(), 2),
        ("last".to_owned(), 3),
    ];

    // One worker ensures both failures are followed by more work in the same batch.
    let results = process_bufreaders_in_par(
        inputs,
        |input| {
            if input == 1 {
                Err(io::Error::new(io::ErrorKind::NotFound, "missing input"))
            } else {
                Ok(Cursor::new(if input == 2 { "bad" } else { "hello world" }))
            }
        },
        |reader| {
            let mut text = String::new();
            reader.read_to_string(&mut text)?;
            if text == "bad" {
                Err(io::Error::new(io::ErrorKind::InvalidData, "invalid input"))
            } else {
                word_count(&mut Cursor::new(text))
            }
        },
        1,
    )?;

    assert_eq!(results.len(), 4);
    assert_eq!(results[0].0, "first");
    assert_eq!(*results[0].1.as_ref().unwrap(), 2);
    assert_eq!(results[1].0, "prepare-error");
    assert_eq!(
        results[1].1.as_ref().unwrap_err().kind(),
        io::ErrorKind::NotFound,
    );
    assert_eq!(results[2].0, "process-error");
    assert_eq!(
        results[2].1.as_ref().unwrap_err().kind(),
        io::ErrorKind::InvalidData,
    );
    assert_eq!(results[3].0, "last");
    assert_eq!(*results[3].1.as_ref().unwrap(), 2);
    Ok(())
}

#[test]
fn test_process_bufreaders_in_par_reports_worker_panic() {
    let result = process_bufreaders_in_par(
        vec![("panic".to_owned(), ())],
        |()| -> io::Result<Cursor<&str>> { panic!("test worker panic") },
        word_count,
        1,
    );

    let error = result.unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Other);
    assert_eq!(error.to_string(), "worker thread panicked");
}

fn main() -> io::Result<()> {
    let texts = vec![
        "hello world!".to_string(),
        "Rust is an amazing language".to_string(),
    ];

    let inputs = texts.into_iter().enumerate().map(|(i, text)| {
        (format!("text-{i:02}"), text)
    });

    let results = process_bufreaders_in_par(
        inputs,
        |text| Ok(Cursor::new(text)),
        word_count,
        8,
    )?;

    for (label, result) in results {
        match result {
            Ok(count) => println!("{label}: {count}"),
            Err(error) => eprintln!("{label}: {error}"),
        }
    }

    println!();

    let files = std::env::args().skip(1).map(|filename| {
        (filename.clone(), filename)
    });

    let results = process_bufreaders_in_par(
        files,
        filename_to_bufreader,
        word_count,
        8,
    )?;

    let mut failed = false;

    for (label, result) in results {
        match result {
            Ok(count) => println!("{label}: {count}"),
            Err(error) => {
                failed = true;
                eprintln!("{label}: {error}");
            }
        }
    }

    if failed {
        return Err(io::Error::other("one or more files failed"));
    }

    Ok(())
}
