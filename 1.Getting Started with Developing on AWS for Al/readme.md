# 🧠 Getting Started with Developing on AWS for AI

Welcome to the **"Getting Started with Developing on AWS for AI"** module — part of the **GenAI and LLMs on AWS** series. This module introduces how to build AI-driven, serverless applications using the Rust programming language and AWS services.

You'll learn to set up your Rust development environment, interact with core AWS services using the AWS SDK for Rust, and build scalable serverless workflows using AWS Lambda.

---

## 📚 Learning Objectives

By the end of this module, you will be able to:

- ✅ Develop serverless AI workflows using AWS Lambda and Rust  
- ✅ Understand the AWS Cloud Computing Framework for AI  
- ✅ Run machine learning projects leveraging AWS GPU-based compute (e.g., SageMaker)  
- ✅ Build, test, and deploy Lambda functions using the Rust toolchain  
- ✅ Access AWS services like S3, DynamoDB, and SageMaker using the Rust SDK  
- ✅ Learn Rust basics: syntax, data types, control flow  
- ✅ Set up Rust and configure your development environment  

---

## 🗂 Directory Structure

```

1. Getting-Started-With-AWS-AI/
│
├── 1.Hello Rust/
│   └── A simple Rust project to get you started with the basics
│
├── 2.Building and Running Axum Greedy Coin/
│   └── A small web service built with Axum demonstrating async Rust and stateful interactions
│
├── CS294-Lecture-3\_1(LlamaIndex to build Advanced Retrieval).pdf
│   └── Lecture notes highlighting concepts like LlamaIndex for advanced retrieval-augmented generation (RAG)

```

---

## 🚀 Prerequisites

- Rust (installed via [rustup](https://rustup.rs/))
- An IDE such as [VS Code](https://code.visualstudio.com/) with the Rust Analyzer extension
- AWS CLI and AWS credentials configured
- Basic familiarity with:
  - AWS Lambda
  - S3 / DynamoDB
  - HTTP APIs
  - Serverless concepts

---

## 🛠️ Getting Started


1. **Install Rust**  

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

2. **Install required components**

   ```bash
   rustup component add rustfmt clippy
   ```

3. **Configure your AWS credentials**

   ```bash
   aws configure
   ```

4. **Navigate into the project folders and run the examples**

   ```bash
   cd "1.Hello Rust"
   cargo run
   ```


## 🧠 Reference

* [AWS SDK for Rust](https://docs.rs/aws-sdk/)
* [Axum - Web Framework](https://docs.rs/axum/)
* [Rust Programming Language Book](https://doc.rust-lang.org/book/)
* [AWS Lambda + Rust](https://github.com/awslabs/aws-lambda-rust-runtime)
* [SageMaker Developer Guide](https://docs.aws.amazon.com/sagemaker/)


