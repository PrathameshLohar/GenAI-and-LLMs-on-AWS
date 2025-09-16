# 🧱 Amazon Bedrock – Foundation Models, Customization & Prompting

This module is part of the **GenAI and LLMs on AWS** series. It focuses on **Amazon Bedrock**, a fully managed service that allows you to build and scale generative AI applications using foundation models from top AI providers via a unified API — without managing infrastructure.

Learn how to access, evaluate, prompt, and customize Bedrock-hosted models using both **Python (Boto3 SDK)** and the **AWS CLI**, and understand how to monitor usage and cost effectively.

---

## 🎯 Learning Objectives

By the end of this module, you will be able to:

- ✅ Explain **Amazon Bedrock** and its core capabilities  
- ✅ Access **foundation models** programmatically using **Boto3**  
- ✅ Run AWS CLI commands to manage Bedrock via **CloudShell**  
- ✅ Invoke models for **text generation and summarization**  
- ✅ Engineer prompts to optimize model performance  
- ✅ Customize models using **fine-tuning** and **knowledge bases**  
- ✅ Assess model quality through evaluation techniques  
- ✅ Set up access and manage **permissions** for Bedrock models  
- ✅ Monitor **usage, cost, and model reliability**  

---

## 🧠 Knowledge Bases in Amazon Bedrock

Knowledge bases for Amazon Bedrock enable **Retrieval Augmented Generation (RAG)** to improve application responses. Data sources are preprocessed into **semantic vector embeddings**. At runtime, user queries are vectorized and used to retrieve relevant context from the knowledge base to augment prompts sent to foundation models.  
🔗 [Learn more →](https://docs.aws.amazon.com/bedrock/latest/userguide/kb-how-it-works.html)

![Knowledge Bases for Amazon Bedrock](Knowledge_base.png)

---

## 🕹️ Agents in Amazon Bedrock

Agents for Amazon Bedrock provide APIs to **create and configure intelligent agents** that can interpret user input, call APIs to fulfill requests, and query knowledge bases — all without needing to write orchestration logic.  
🔗 [Learn more →](https://docs.aws.amazon.com/bedrock/latest/userguide/agents-how.html)

![Agents for Amazon Bedrock](Agents_for_Amazon_Bedrock.png)

---

## 🗂 Directory Structure

```

3.Amazon-Bedrock/
│
├── \[BEDROCK] Claude 3 Technical Deep Dive.pdf
│   └── In-depth technical breakdown of Claude 3 on Amazon Bedrock
│
├── boto3.py
│   └── Python script for invoking Bedrock models using Boto3
│
├── Python\_List\_Bedrock\_Foundation\_Models.py
│   └── Lists available Bedrock foundation models via Boto3
│
├── Python\_List\_Bedrock\_Foundation\_Models.rs
│   └── (Rust version) Lists available Bedrock foundation models
│
├── User\_Guide-Bedrock.pdf
│   └── Official user guide for working with Amazon Bedrock
│
├── readme.md
│   └── Internal documentation or setup instructions

````

---

## 🚀 Getting Started

### 1. Set Up AWS CLI and Boto3

Make sure you have the AWS CLI and Python SDK (`boto3`) installed and configured.

```bash
# Install AWS CLI
pip install awscli --upgrade

# Install Boto3
pip install boto3

# Configure credentials
aws configure
````

### 2. Explore Available Foundation Models

Use the provided scripts to list and interact with available models on Bedrock:

```bash
# List models with Python
python Python_List_Bedrock_Foundation_Models.py

# Invoke a model
python boto3.py
```

---

## 📚 Key Resources

* 📄 **\[BEDROCK] Claude 3 Technical Deep Dive.pdf**
  In-depth technical guide on using Claude 3 with Bedrock

* 🐍 **boto3.py**
  A quickstart script for sending prompts and receiving model outputs using Boto3

* 📘 **User\_Guide-Bedrock.pdf**
  Detailed documentation on Bedrock features and APIs

---

## 💡 Tip

Use prompt engineering best practices to get optimal responses from foundation models:

* Use clear and specific language
* Provide examples or structure
* Include context where possible
* Iterate and refine your prompts based on outputs

---
