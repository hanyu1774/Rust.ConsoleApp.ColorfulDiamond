mod flows;
mod models;
mod workflows;

use workflows::workflow;

fn main() {
    workflow::run();
}
