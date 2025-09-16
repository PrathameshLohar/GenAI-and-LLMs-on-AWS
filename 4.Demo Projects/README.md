# 🧪 Module 4: Demo Projects – Apply What You’ve Learned

This module is designed to **challenge you** to apply the concepts from previous modules — including Amazon Bedrock, AWS Lambda, prompt engineering, and CodeWhisperer — by building and experimenting with real-world demo projects.

Each directory in this module contains a **standalone project** that integrates GenAI or LLM concepts with AWS services and serverless functions.

---

## 🎯 Learning Objectives

By the end of this module, you will be able to:

- ✅ Apply course concepts to build challenge-based demo projects  
- ✅ Develop and debug functions used in LLM-based agents  
- ✅ Integrate functions into orchestration pipelines  
- ✅ Process inputs and outputs from agents or prompts  
- ✅ Benchmark performance of deployed functions or workflows  
- ✅ Extend solutions with new ideas and components  

---

## 🗂️ Project Directory Overview

```

4.Demo-Projects/
│
├── add-url/
│   └── A demo function for URL manipulation or extraction
│
├── divide-by-two/
│   └── A simple Lambda function that processes numeric inputs
│
├── marco-polo-lambda/
│   └── Serverless game logic based on classic "Marco Polo" using LLM-based input evaluation
│
├── new-lambda-project/
│   └── Placeholder for starting a new AWS Lambda-based GenAI function
│
├── polars-lambda/
│   └── Lambda integration with Rust + Polars (dataframe library) for processing data
│
├── polars-lambda-axum/
│   └── Axum-based HTTP API using Polars for advanced data processing
│
├── rust-add/
│   └── A basic addition operation implemented in Rust for deployment to Lambda
│
├── Rust\_polars-AWS\_lambda.png
│   └── Diagram showing Rust + Polars architecture for serverless data processing
│
├── Makefile
│   └── Build automation for the projects (e.g., build, test, deploy)
│
├── README.md
│   └── This file

````

---

##  Architecture Diagram

The following diagram illustrates how **Rust + Polars** is used in a Lambda-based data transformation pipeline:

![Rust Polars AWS Lambda](Rust_polars-AWS_lambda.png)

---

## 🚀 Getting Started

### Prerequisites

- Rust toolchain (via [rustup.rs](https://rustup.rs))
- AWS CLI configured (`aws configure`)
- `cargo-lambda` (if using Rust with AWS Lambda)
- Python (if using Python-based scripts)
- Node.js and SAM CLI (optional for orchestration)

### Example: Run `polars-lambda`

```bash
cd polars-lambda
cargo build --release
# Package and deploy using your preferred method (SAM, CDK, or CLI)
````

---

## 📌 Tips

* Try extending existing projects with more advanced prompt engineering logic.
* Use CodeWhisperer to assist with boilerplate or Bash automation.
* Measure performance before and after optimization steps.
* Share your results by opening issues or submitting improvements in the parent repo!

---

## 📚 References

- 📦 [Cargo Lambda](https://www.cargo-lambda.info/)  
- 🦀 [Rust Runtime for AWS Lambda](https://github.com/awslabs/aws-lambda-rust-runtime)  
- 🧪 [http-axum-example](https://github.com/awslabs/aws-lambda-rust-runtime/tree/main/examples/http-axum)  
- 🎥 Watch on [O'Reilly: Rust + AWS Lambda](https://learning.oreilly.com/videos/rust-aws-lambda/08182023VIDEOPAIML/)

![rust-as-lambda](https://github.com/nogibjj/aws-lambda-rust/assets/58792/06fa010b-f38c-4896-9600-8ae8d06245ac)

