"use client";

import { useEffect, useState } from "react";

type User = {
  id: number;
  email: string;
  first_name: string;
  last_name: string;
};

export default function Home() {
  const [users, setUsers] = useState<User[]>([]);

  useEffect(() => {
    const fetchUsers = async () => {
      try {
        const response = await fetch("https://reqres.in/api/users");
        const data = await response.json();
        setUsers(data.data);
      } catch (error) {
        console.error("Error fetching users:", error);
      }
    };

    fetchUsers();
  }, []);

  if (users.length === 0) {
    return <div className="m-10">Loading...</div>;
  }

  return (
    <div className="flex gap-4 flex-wrap m-10">
      {users.map((user) => (
        <div
          key={user.id}
          className="flex flex-col p-4 border border-blue-200 bg-blue-50 rounded-lg text-blue-800 font-medium"
        >
          <p>
            {user.first_name} {user.last_name}
          </p>
          <p>{user.email}</p>
        </div>
      ))}
    </div>
  );
}
