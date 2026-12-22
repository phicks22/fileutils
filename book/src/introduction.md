# Introduction

fileutils: a command line tool to quickly inspect binary files

# Motivation

Have you ever wanted to say "fu" to your machine when you inevitably make a syntax error or
forget to import a package while trying to view a binary file in a REPL? Well now you can with
**fu** (fileutils)!

When I'm iterating on a method or running analyses, I found myself rewriting the same viewing
functionalities for binary data files across all of my projects. For example, I typically end
up performing similar functionalities with parquet files:

- Printing a slice of the table.
- Identifying the columns and types in a table
- Identifying the unique values of particular columns
- Convering to csv to send to non-technical collaborators

I got annoyed rewriting everything, so I build a simple CLI to work across all of my projects.

# Scope

Fu is simply a tool to view the contents of binary files. There are some filtering functionalities,
but those are currently few and far between. I will add functionalities as my annoyance with repetitive
actions increases over time.

I hope this tool will calm your nervous system as it has done for me.

Currently supported file types:

- parquet
- BSON
