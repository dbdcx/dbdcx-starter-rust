mod greeting;

use std::sync::Arc;

use dbdcx::Error;
use dbdcx::arrow_array::{Array, ArrayRef, RecordBatch, StringArray};
use dbdcx::arrow_buffer::Buffer;
use dbdcx::arrow_schema::{DataType, Field, Schema};
use dbdcx::functions::{
    Description, Function, HostContext, Metadata, Reporter, ScalarFunction, Scheduler, Task, Worker,
};

pub struct Hello;

impl ScalarFunction for Hello {
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Description::scalar(DataType::Utf8)
    }

    async fn prepare_evaluator(_: &Metadata, _: &Buffer, _: &HostContext) -> Result<Self, Error> {
        Ok(Self)
    }

    async fn evaluate(&mut self, batch: &RecordBatch, _: &mut Reporter) -> Result<ArrayRef, Error> {
        let names = batch
            .columns()
            .first()
            .and_then(|column| column.as_any().downcast_ref::<StringArray>())
            .ok_or("hello expects a varchar column")?;
        let greetings = names.iter().map(|name| name.map(greeting::greet));
        Ok(Arc::new(greetings.collect::<StringArray>()))
    }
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

    async fn run(metadata: &Metadata, scheduler: &mut Scheduler) -> Result<(), Error> {
        let text = metadata.string_argument(0)?;
        // The worker can run in another Wasm instance. Pass its input as bytes.
        let task = Task::new(emit_words).constant_state(text).produces_output();
        scheduler.schedule_task(task).await?;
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

// The registration section is specific to Wasm. The native tests also compile this crate.
#[cfg(target_arch = "wasm32")]
dbdcx::export! {
    scalar "hello" => Hello,
    table "words" => Words,
}
