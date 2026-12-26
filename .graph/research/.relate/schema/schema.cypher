CREATE RANGE INDEX `repo_name` FOR (n:`Repo`) ON (n.`name`);
CREATE RANGE INDEX `req_name` FOR (n:`Requirement`) ON (n.`name`);
CREATE RANGE INDEX `req_status` FOR (n:`Requirement`) ON (n.`status`);
CREATE CONSTRAINT `markdown_key_File_name` FOR (n:`File`) REQUIRE (n.`name`) IS KEY;
CREATE CONSTRAINT `markdown_key_Pitfall_name` FOR (n:`Pitfall`) REQUIRE (n.`name`) IS KEY;
CREATE CONSTRAINT `markdown_key_Repo_name` FOR (n:`Repo`) REQUIRE (n.`name`) IS KEY;
CREATE CONSTRAINT `markdown_key_Requirement_name` FOR (n:`Requirement`) REQUIRE (n.`name`) IS KEY;
