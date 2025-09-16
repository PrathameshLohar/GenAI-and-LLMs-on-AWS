# 🧠 GenAI and LLMs on AWS

This repository contains hands-on resources, demo projects, and modular guides to help developers and ML engineers design, build, and deploy **Generative AI solutions** using **AWS services** like Amazon Bedrock, AWS Lambda, and CodeWhisperer.

You'll explore how to integrate large language models (LLMs) into serverless and scalable architectures, apply prompt engineering techniques, and customize foundation models for production workloads.

---

## 🚀 What You'll Learn

- Deploy and manage large language models (LLMs) using AWS-native tools  
- Choose the right LLM architecture and provider using services like Amazon Bedrock  
- Optimize cost, performance, and scalability using auto-scaling, spot instances, and containers  
- Monitor and log LLM usage and metrics to detect issues and improve reliability  
- Build secure and maintainable pipelines for model deployment and updates  
- Ensure responsible and compliant deployment practices (e.g. privacy, controlled rollouts)  
- Use tools like CodeWhisperer to accelerate development workflows  
- Leverage real AWS infrastructure and serverless patterns through hands-on examples  

> 🔧 Whether you're a machine learning engineer, backend developer, or cloud architect — these projects will help you apply GenAI in production-ready ways.

---

## 📦 Modules

Each module is self-contained and includes its own `README.md`, code, and examples.

---

### 📘 1. [Getting Started with Developing on AWS for AI](./1.Getting%20Started%20with%20Developing%20on%20AWS%20for%20Al/)

Set up a development environment for AI workflows using **Rust** and the **AWS SDK**. Learn to build serverless functions with Lambda and interact with services like S3, DynamoDB, and SageMaker.

**Includes:**  
🦀 Rust setup · ☁️ Lambda deployment · 📦 AWS SDK (Rust) · 🧪 AI workflows

---

### 🤖 2. [AI Pair Programming: From CodeWhisperer to Prompt Engineering](./2.Al%20Pair%20Programming%20from%20CodeWhisperer%20to%20Prompt%20Engineering/)

Leverage **Amazon CodeWhisperer** and prompt engineering techniques to build faster. Write CLI tools, create reusable Bash functions, and shape model output using advanced prompts.

**Includes:**  
💡 CodeWhisperer demos · 🧠 Prompt engineering · 🖥️ CLI tools · 📜 Bash functions

---

### 🧱 3. [Amazon Bedrock: Foundation Models, Prompting & Customization](./3.Amazon%20Bedrock/)

Explore the capabilities of **Amazon Bedrock** — including model access via Boto3, prompt invocation, fine-tuning, and using knowledge bases and agents.

**Includes:**  
🧠 Bedrock SDK usage · 📊 Prompt tuning · 📚 Knowledge bases · 🕹️ Agents

---

### 🧪 4. [Demo Projects: Building GenAI Solutions](./4.Demo%20Projects/)

Apply what you've learned by building complete mini-projects and Lambda functions with GenAI integration — using both **Rust** and **Python** runtimes.

**Includes:**  
🛠️ Real-world functions · 🦀 Rust + Polars · 🧪 Lambda workflows · 📈 Performance testing

---

## 📚 References

- [Amazon Bedrock](https://aws.amazon.com/bedrock/)
- [Amazon SageMaker](https://aws.amazon.com/sagemaker/)
- [AWS Lambda](https://aws.amazon.com/lambda/)
- [Amazon CodeWhisperer](https://aws.amazon.com/codewhisperer/)
- [AWS Rust SDK](https://github.com/awslabs/aws-sdk-rust)
- [Cargo Lambda](https://www.cargo-lambda.info/)

---

## 🚀 Getting Started

You can begin with any module. We recommend starting with [Module 1](./1.Getting%20Started%20with%20Developing%20on%20AWS%20for%20Al/) if you're new to serverless or AWS development with Rust.

To deploy projects, ensure you have:

- AWS CLI configured (`aws configure`)
- Rust and/or Python installed (depending on module)
- `cargo-lambda` or SAM CLI (for Lambda projects)

---

## 🗣 Feedback

Have suggestions or want to contribute improvements? Feel free to open issues in the appropriate module directories.

