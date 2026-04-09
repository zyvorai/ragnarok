import { Link } from "react-router-dom";

export default function NotFound() {
  return (
    <div className="flex flex-col items-center justify-center py-20">
      <h2 className="text-6xl font-bold text-primary-500 mb-4">404</h2>
      <p className="text-sm text-slate-500 mb-8">Page not found</p>
      <Link
        to="/"
        className="px-4 py-2 bg-primary-500 text-white text-sm rounded-md hover:bg-primary-600 transition-colors"
      >
        Back to Dashboard
      </Link>
    </div>
  );
}
