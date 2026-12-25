mod greeting;

use std::sync::Arc;

use dbdcx::Error;
use dbdcx::arrow_array::{Array, ArrayRef, Int64Array, RecordBatch, StringArray};
use dbdcx::arrow_buffer::Buffer;
use dbdcx::arrow_schema::{DataType, Field, Schema};
use dbdcx::functions::{
    Description, Function, HostContext, InputDescriptor, Metadata, Reporter, RunContext, ScalarFunction,
    ScalarRunContext, ScalarWork, TableWork, Worker,
};

pub struct Hello;

impl ScalarFunction for Hello {
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Description::scalar(DataType::Utf8)
    }

    async fn run(_: &Metadata, cx: &mut ScalarRunContext<'_>) -> Result<(), Error> {
        cx.yield_work(ScalarWork::map(greet_batch)).await?;
        Ok(())
    }
}

async fn greet_batch(batch: &RecordBatch, _: &mut Reporter) -> Result<ArrayRef, Error> {
    let names = batch
        .columns()
        .first()
        .and_then(|column| column.as_any().downcast_ref::<StringArray>())
        .ok_or("hello expects a varchar column")?;
    let greetings = names.iter().map(|name| name.map(greeting::greet));
    Ok(Arc::new(greetings.collect::<StringArray>()))
}

pub struct Words;

impl Words {
    fn schema() -> Schema {
        Schema::new(vec![Field::new("word", DataType::Utf8, false)])
    }
}

impl Function for Words {
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Description::from_schema(&Self::schema())
    }

    async fn run(metadata: &Metadata, scheduler: &mut RunContext) -> Result<(), Error> {
        let text = metadata.string_argument(0)?;
        // The worker can run in another Wasm instance. Pass its input as bytes.
        let task = TableWork::new(emit_words).constant_state(text).produces_output();
        scheduler.yield_work(task).await?;
        Ok(())
    }
}

async fn emit_words(state: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let text = str::from_utf8(state).map_err(|_| "words expects UTF-8")?;
    let words = StringArray::from_iter_values(text.split_ascii_whitespace());
    if !words.is_empty() {
        let batch = RecordBatch::try_new(Arc::new(Words::schema()), vec![Arc::new(words)])
            .map_err(|error| Error::new(error.to_string()))?;
        worker.emit_rows(&batch).await?;
    }
    Ok(Vec::new())
}

// A pipelined table function can emit a batch as soon as it has read one.
pub struct WordLengths;

impl WordLengths {
    fn schema() -> Schema {
        Schema::new(vec![
            Field::new("word", DataType::Utf8, true),
            Field::new("length", DataType::Int64, true),
        ])
    }
}

impl Function for WordLengths {
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Ok(Description {
            inputs: vec![InputDescriptor::pipelined()],
            ..Description::from_schema(&Self::schema())?
        })
    }

    async fn run(_: &Metadata, scheduler: &mut RunContext) -> Result<(), Error> {
        let task = TableWork::new(measure_words).consumes_input(0).produces_output();
        scheduler.yield_work(task).await?;
        Ok(())
    }
}

async fn measure_words(_: &Buffer, worker: &mut Worker) -> Result<Vec<u8>, Error> {
    let schema = Arc::new(WordLengths::schema());
    while let Some(batch) = worker.next_input().await? {
        let [column] = batch.columns() else {
            return Err("word_lengths expects a table with one varchar column".into());
        };
        let words = column
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("word_lengths expects a table with one varchar column")?;
        let lengths: Int64Array = words
            .iter()
            .map(|word| word.map(|s| s.chars().count() as i64))
            .collect();
        let rows = RecordBatch::try_new(schema.clone(), vec![column.clone(), Arc::new(lengths)])
            .map_err(|error| Error::new(error.to_string()))?;
        worker.emit_rows(&rows).await?;
    }
    Ok(Vec::new())
}

// The registration section is specific to Wasm. The native tests also compile this crate.
#[cfg(target_arch = "wasm32")]
dbdcx::export! {
    scalar "hello" => Hello,
    table "words" => Words,
    table "word_lengths" => WordLengths,
}
